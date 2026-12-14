//! The SDK of the ML-DSA-44 (FIPS 204) verifier for Vector accounts.
//!
//! An account is created with the public key, and the verifier adds the key
//! expanded: [`IDENTITY_LEN`] bytes in all. A signature is over
//! `"vector:" || digest`, with an empty context.
#![cfg_attr(not(feature = "client"), no_std)]

use solana_address::declare_id;
#[cfg(feature = "client")]
use vector_signer::{signed, SignError, VectorSigner};

#[cfg(feature = "idl")]
codama::codama_program!(name = "vector-mldsa44");
declare_id!("MLDSA44TaUaTDm3hyxNPM5JTq4ZnjVLeRKicWeXuWzA");

/// Length of a public key: what an account is created with.
pub const PUBLIC_KEY_LEN: usize = 1_312;

/// Length of the identity: the public key, then the prepared key.
pub const IDENTITY_LEN: usize = PUBLIC_KEY_LEN + 20_544;

/// Length of a signature.
pub const SIGNATURE_LEN: usize = 2_420;

/// The signer of a public key, for everything in `vector-signer`. `sign`
/// signs the bytes it is given, with an empty context.
#[cfg(feature = "client")]
pub fn signer<'a>(
    public_key: &[u8; PUBLIC_KEY_LEN],
    mut sign: impl FnMut(&[u8]) -> Result<[u8; SIGNATURE_LEN], SignError> + 'a,
) -> VectorSigner<'a> {
    VectorSigner::new(ID, public_key, SIGNATURE_LEN, move |digest| {
        Ok(sign(&signed(digest))?.to_vec())
    })
    .with_identity_len(IDENTITY_LEN)
}

/// `Verify`, the program's one instruction, as the IDL has it:
/// `vector_signer::execute` builds it. Check that the account's key signed
/// `digest`. Vector's `Advance`, later in the transaction, checks that the
/// digest is that transaction. The data is the signature alone.
#[allow(dead_code)]
#[cfg_attr(
    feature = "idl",
    derive(codama::CodamaInstruction),
    codama(account(name = "vector", docs = "The vector account, which stores the key")),
    codama(account(
        name = "digest",
        docs = "The digest, as an address: no account is there"
    )),
    codama(account(name = "next", docs = "The vector account again: the key stays"))
)]
struct Verify {
    signature: [u8; 2420],
}
const _: () = assert!(size_of::<Verify>() == SIGNATURE_LEN);
