//! The ML-DSA-44 (FIPS 204) verifier for Vector accounts, with SHAKE128/256
//! and an empty context. See [`vector_interface`].
//!
//! Verifying against the 1,312-byte public key expands it first, at about a
//! million compute units. So the identity is the public key and then the
//! key already expanded, its prepared form: 21,856 bytes.
//!
//! An account is created with the public key, and `Expand` returns the
//! prepared key a polynomial at a time, each computed from the public key
//! in the account, as Vector's `Initialize` appends them.
//!
//! # Expand
//!
//! See [`vector_interface`]. Returns the next of the prepared key's twenty
//! polynomials, 1,024 bytes each, then the 64-byte hash of the public key,
//! then nothing.
//!
//! Before the first, it refuses a key that anyone can sign for (see
//! [`forgeable`]) with [`MlDsa44Error::ForgeableKey`], so the account of
//! one never finishes and a `Migrate` to one fails.
//!
//! # Verify
//!
//! See [`vector_interface::verify`]. A signature is 2,420 bytes, over
//! `"vector:" || digest`.
#![no_std]

use pinocchio::{cpi::set_return_data, error::ProgramError, AccountView, Address, ProgramResult};
use solana_ml_dsa::ml_dsa_44::{PreparedPoly, PreparedVerifyingKey, Signature, VerifyingKey};
use vector_interface::{key_and_added, signed, Entry, EXPAND_LEN, IDENTITY};

pinocchio::program_entrypoint_with_r2!(process_instruction);
// Nothing allocates: every buffer is on the stack. An allocation panics.
pinocchio::no_allocator!();
pinocchio::nostd_panic_handler!();

/// A prepared key, with SHAKE128/256 as FIPS 204 specifies.
type PreparedKey = PreparedVerifyingKey<false>;

pub use vector_mldsa44::ID;
use vector_mldsa44::{MlDsa44Error, IDENTITY_LEN, PUBLIC_KEY_LEN, SIGNATURE_LEN};

// The lengths clients build with are the keys' own.
const _: () = assert!(PUBLIC_KEY_LEN == VerifyingKey::<false>::BYTE_LEN);
const _: () = assert!(IDENTITY_LEN == PUBLIC_KEY_LEN + PreparedKey::BYTE_LEN);
const _: () = assert!(SIGNATURE_LEN == size_of::<Signature>());
// A polynomial is one `Expand`. The prepared key is read in place, as
// 32-bit coefficients, so it starts at a multiple of 4 in the account.
const _: () = assert!(size_of::<PreparedPoly>() == EXPAND_LEN);
const _: () = assert!((IDENTITY + PUBLIC_KEY_LEN).is_multiple_of(4));

pub fn process_instruction(
    program_id: &Address,
    accounts: &mut [AccountView],
    instruction_data: &[u8],
) -> ProgramResult {
    // The interface checks the account, and its `mutable_len`, for both.
    vector_interface::verify(program_id, 0, accounts, instruction_data, verify)?;
    match accounts {
        [vector] => expand(vector),
        _ => Ok(()),
    }
}

/// `Expand`: return what follows the identity `vector` holds so far.
fn expand(vector: &AccountView) -> ProgramResult {
    let account = vector.try_borrow()?;
    let (public_key, prepared) = key_and_added(&account).ok_or(ProgramError::InvalidAccountData)?;
    let public_key = VerifyingKey::<false>::ref_from_bytes(public_key)
        .map_err(|_| ProgramError::InvalidAccountData)?;

    // Vector appends exactly what this returns, so the prepared key so far
    // is whole polynomials, and then the hash.
    if prepared.len() == PreparedKey::BYTE_LEN {
        return Ok(());
    }
    if prepared.len() == PreparedKey::PUBLIC_KEY_HASH_OFFSET {
        set_return_data(&public_key.public_key_hash());
        return Ok(());
    }
    if prepared.is_empty() && forgeable(public_key.as_bytes()) {
        return Err(MlDsa44Error::ForgeableKey.into());
    }
    let mut polynomial = PreparedPoly::ZERO;
    public_key
        .prepare_poly_into(prepared.len() / EXPAND_LEN, &mut polynomial)
        .map_err(|_| ProgramError::InvalidAccountData)?;
    set_return_data(polynomial.as_bytes());
    Ok(())
}

/// ML-DSA-44's modulus, and the bound under which a coefficient's high bits
/// are zero (FIPS 204, Table 1: `gamma2 = (q - 1) / 88`).
const Q: u32 = 8_380_417;
const GAMMA2: u32 = (Q - 1) / 88;
/// How many coefficients of a challenge are not zero (FIPS 204, Table 1).
const TAU: usize = 39;
// `t1` is shifted by `2^13` (`d`): its largest, 1,023, lands on `q - 1`.
const _: () = assert!(GAMMA2 == 95_232 && (1 << 13) * 1023 == Q - 1);

/// Whether anyone can sign for `public_key`, by a row of its `t1` that the
/// 39 coefficients farthest from zero once shifted, `2^13 * a`, are together
/// no farther from than `gamma2`. Four such rows make `-c * 2^13 * t1` round
/// to zero for every challenge `c`, so that `z = 0` with no hints verifies
/// any message (FIPS 204, Algorithm 8, with `A * z` gone): any one is
/// refused. An honest key's rows are about 150,000,000 away.
///
/// A key made from short `(s1, s2)` that someone else knows passes: only
/// who holds the private key can tell.
fn forgeable(public_key: &[u8; PUBLIC_KEY_LEN]) -> bool {
    // `rho`, then the four rows of `t1`, 10 bits a coefficient.
    public_key[32..].as_chunks::<320>().0.iter().any(|row| {
        // The farthest so far, the nearest of them first.
        let mut farthest = [0; TAU];
        for group in row.as_chunks::<5>().0 {
            let mut packed = [0; 8];
            packed[..5].copy_from_slice(group);
            let packed = u64::from_le_bytes(packed);
            for j in 0..4 {
                let shifted = ((packed >> (10 * j)) as u32 & 0x3ff) << 13;
                let distance = shifted.min(Q - shifted);
                // One is enough for the row: an honest key's first.
                if distance > GAMMA2 {
                    return false;
                }
                if distance > farthest[0] {
                    farthest[0] = distance;
                    let nearest = (1..TAU).fold(0, |min, i| match farthest[i] < farthest[min] {
                        true => i,
                        false => min,
                    });
                    farthest.swap(0, nearest);
                }
            }
        }
        farthest.iter().sum::<u32>() <= GAMMA2
    })
}

/// Check that the key `identity` signed `entry`'s digest.
pub fn verify(identity: &[u8], entry: Entry) -> ProgramResult {
    // Read in place, as 32-bit coefficients, after the public key.
    let key = identity
        .get(PUBLIC_KEY_LEN..)
        .and_then(|prepared| PreparedKey::ref_from_bytes(prepared).ok())
        .ok_or(ProgramError::InvalidAccountData)?;
    let signature = Signature::ref_from_bytes(entry.signature)
        .map_err(|_| ProgramError::InvalidInstructionData)?;
    key.verify(&signed(entry.digest), signature)
        .map_err(|_| ProgramError::MissingRequiredSignature)
}
