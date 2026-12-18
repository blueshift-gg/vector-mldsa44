import { PublicKey } from "@solana/web3.js";

import { verifierKey, type Key } from "@blueshift-gg/vector";

/** A copy of `bytes`, which came from the caller, if there are `length` of them. */
function exactly(length: number, bytes: Uint8Array, what: string): Uint8Array {
  if (bytes.length !== length) throw new Error(`${what} is ${length} bytes, got ${bytes.length}`);
  return Uint8Array.from(bytes);
}

/** Length of an ML-DSA-44 signature. */
export const MLDSA44_SIGNATURE_LEN = 2420;

/** Length of what the account stores: the public key, and the expansion its verifier adds. */
export const MLDSA44_IDENTITY_LEN = 21856;

/** The verifier program's own errors, as `ProgramError::Custom(code)`. */
export enum MlDsa44Error {
  /** Anyone can forge a signature for the key: its account never finishes. */
  ForgeableKey = 0x100,
}

/** The ML-DSA-44 (FIPS 204) verifier. */
export const MLDSA44 = new PublicKey("MLDSA44TaUaTDm3hyxNPM5JTq4ZnjVLeRKicWeXuWzA");

/** A 1,312-byte public key. Its private key signs the message with an empty context. */
export function mldsa44(publicKey: Uint8Array): Key {
  return verifierKey({
    verifier: MLDSA44,
    signatureLength: MLDSA44_SIGNATURE_LEN,
    identity: exactly(1312, publicKey, "An ML-DSA-44 public key"),
    identityLength: MLDSA44_IDENTITY_LEN,
  });
}
