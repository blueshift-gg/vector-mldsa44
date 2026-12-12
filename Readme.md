# ML-DSA-44 for Vector

A [Vector](https://github.com/blueshift-gg/vector) account controlled by an ML-DSA-44 key, the post-quantum signature NIST standardized as [FIPS 204](https://csrc.nist.gov/pubs/fips/204/final). Verified onchain by [`solana-ml-dsa`](https://github.com/blueshift-gg/solana-ml-dsa).

> [!WARNING]
> In audit, and not deployed.

| | |
|---|---|
| Program ID | `MLDSA44TaUaTDm3hyxNPM5JTq4ZnjVLeRKicWeXuWzA` |
| Identity | the 1,312-byte public key, then 20,544 bytes prepared from it |
| Signature | 2,420 bytes, SHAKE128/256, empty context |
| The key signs | `"vector:" \|\| message` |
| Compute units | 260K, with the `Advance`; about 1.12M once, to register |
| Account | 21,968 bytes, 0.154 SOL of rent |

## Use it

```rust
use solana_vector_sdk::{execute, Options};

let mut signer = solana_vector_mldsa44_sdk::signer(&public_key, |bytes| Ok(key.try_sign(bytes, &[])?));
let executed = execute(
    &mut [signer.at(nonce)],
    &fee_payer,
    &instructions,
    &Options { valid_until: Some(slot + 150), ..Options::default() },
)?;
```

```ts
import { execute } from "@blueshift-gg/vector";
import { mldsa44Signer } from "@blueshift-gg/vector/mldsa44";

const signer = mldsa44Signer(publicKey, (bytes) => ml_dsa44.sign(bytes, secretKey));
const { instructions } = await execute({
  signers: [{ signer, nonce }],
  feePayer,
  instructions: actions,
  validUntil: slot + 150,
});
```

The SDK hands your function exactly the bytes the key signs, and never sees the key. `initialize` is three instructions here, which fit one transaction. Key and signature need a [V1 transaction](https://solana.com/upgrades/larger-transaction-sizes), which the SDK builds by default.

`initialize` creates the account, and everything else that is the same for every verifier is in the [Vector Readme](https://github.com/blueshift-gg/vector#use-it).

## The prepared key

Expanding the public key costs about a million compute units. So it is done once: as Vector creates the account, this program returns the expanded key a polynomial at a time, and Vector stores it after the public key. `Verify` reads it there.

```text
Initialize(public key)    creates the account, and adds 8 polynomials
Initialize()              10 more: an account grows 10,240 bytes an instruction
Initialize()              the last 2, and the 64-byte hash of the public key
```

Nobody can store a wrong one. Every byte after the public key is this program's answer, computed onchain from the public key in the account. The three can be sent apart, by anyone, and the account acts for no one until the last.

It refuses a next key: an ML-DSA-44 account keeps its key.

## This repository

```text
program/    the verifier: `verify` and `expand` on solana-vector-verifier
sdk/        solana-vector-mldsa44-sdk: its address, lengths and signer. The program takes its ID from here
idl.json    the IDL, read from the SDK by Codama
```

```sh
cargo build-sbf --arch v3 --manifest-path program/Cargo.toml
cargo test --workspace
```

The tests run this program with Vector's, through Vector's [test harness](https://github.com/blueshift-gg/vector/tree/master/crates/testing).

## License

[MIT](LICENSE)
