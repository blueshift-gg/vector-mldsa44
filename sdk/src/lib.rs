//! The SDK of the ML-DSA-44 (FIPS 204) verifier for Vector accounts.
//!
//! An account is created with the public key, and the verifier adds the key
//! expanded: [`IDENTITY_LEN`] bytes in all. A signature is over
//! `"vector:" || digest`, with an empty context.
#![cfg_attr(not(feature = "client"), no_std)]

use pinocchio::error::ProgramError;
use solana_address::declare_id;
#[cfg(feature = "client")]
use solana_address::Address;

#[cfg(feature = "idl")]
codama::codama_program!(name = "vector-mldsa44");
declare_id!("MLDSA44TaUaTDm3hyxNPM5JTq4ZnjVLeRKicWeXuWzA");

/// Length of a public key: what an account is created with.
pub const PUBLIC_KEY_LEN: usize = 1_312;

/// Length of the identity: the public key, then the prepared key.
pub const IDENTITY_LEN: usize = PUBLIC_KEY_LEN + 20_544;

/// Length of a signature.
pub const SIGNATURE_LEN: usize = 2_420;

/// The program's own errors, as `ProgramError::Custom(code)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "idl", derive(codama::CodamaErrors))]
#[repr(u32)]
pub enum MlDsa44Error {
    /// Anyone can forge a signature for the key: its `t1` makes one with
    /// `z = 0` and no hints verify any message. Its account never finishes.
    #[cfg_attr(
        feature = "idl",
        codama(error("Anyone can forge a signature for the key"))
    )]
    ForgeableKey = 0x100,
}

impl From<MlDsa44Error> for ProgramError {
    fn from(error: MlDsa44Error) -> Self {
        ProgramError::Custom(error as u32)
    }
}

/// An ML-DSA-44 public key, for everything in `vector-signer`. Its private
/// key signs the message with an empty context.
#[cfg(feature = "client")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MlDsa44 {
    public_key: [u8; PUBLIC_KEY_LEN],
}

#[cfg(feature = "client")]
impl MlDsa44 {
    /// The key of `public_key`.
    pub fn new(public_key: [u8; PUBLIC_KEY_LEN]) -> Self {
        Self { public_key }
    }
}

#[cfg(feature = "client")]
impl vector_signer::Key for MlDsa44 {
    type Update = ();

    fn verifier(&self) -> Address {
        ID
    }

    fn identity(&self) -> Vec<u8> {
        self.public_key.to_vec()
    }

    fn identity_len(&self) -> usize {
        IDENTITY_LEN
    }

    fn update(&self, _: &()) -> Result<Vec<u8>, vector_signer::SignError> {
        Ok(Vec::new())
    }

    fn signature_len(&self) -> usize {
        SIGNATURE_LEN
    }
}

/// `Verify`, the program's one instruction, as the IDL has it:
/// `vector_signer::execute` builds it. Check that the account's key signed
/// `digest`. Vector's `Advance`, later in the transaction, checks that the
/// digest is that transaction. The data is the signature alone: the key never
/// changes, so the account's `state_len` is 0 and it has no state.
#[allow(dead_code)]
#[cfg_attr(
    feature = "idl",
    derive(codama::CodamaInstruction),
    codama(account(name = "vector", docs = "The vector account, which stores the key")),
    codama(account(
        name = "digest",
        docs = "The digest, as an address: no account is there",
        display(skip = always)
    )),
    codama(display(
        intent = "Verify ML-DSA-44 signature",
        interpolated_intent = "Verify ML-DSA-44 signature by vector ${accounts.vector}"
    ))
)]
struct Verify {
    signature: [u8; 2420],
}
const _: () = assert!(size_of::<Verify>() == SIGNATURE_LEN);
