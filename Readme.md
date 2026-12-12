# ML-DSA-44 for Vector

A [Vector](https://github.com/blueshift-gg/vector) account controlled by an ML-DSA-44 key, the post-quantum signature NIST standardized as [FIPS 204](https://csrc.nist.gov/pubs/fips/204/final). Verified onchain by [`solana-ml-dsa`](https://github.com/blueshift-gg/solana-ml-dsa).

> [!WARNING]
> In audit, and not deployed. The program ID is a placeholder.

| | |
|---|---|
| Program ID | `8pDjwAqThtE93dqcF4oa9ijsnQyiZV7qBcTuqJ6Hh59x` |
| Identity | the 1,312-byte public key, then 20,544 bytes prepared from it |
| Signature | 2,420 bytes, SHAKE128/256, empty context |
| The key signs | `"vector:" \|\| message` |
| Compute units | 262K, with the `Advance`; about 1.15M once, to register |
| Account | 21,968 bytes, 0.154 SOL of rent |

## Use it

Registering takes three `Initialize`s, which fit one transaction:

```rust
use solana_vector_mldsa44_sdk::{ID as MLDSA44, IDENTITY_LEN};

let register = create_initialize_instructions(&payer, &MLDSA44, &public_key, IDENTITY_LEN);
```

Then sign as for any verifier:

```rust
use solana_vector_mldsa44_sdk::ID as MLDSA44;

let advance = sign_advance_instructions(
    AdvanceSigner::new(&MLDSA44, &public_key),
    &nonce,
    |message| key.try_sign(&signed(message), &[]).unwrap(),
    &[],
    &[passthrough],
    None,
    None,
);
```

```ts
import { MLDSA44, signMessageMlDsa44 } from "@blueshift-gg/vector/mldsa44";

const advance = signAdvanceInstructions(
  { verifier: MLDSA44, identity: keypair.publicKey, nonce },
  (message) => signMessageMlDsa44(keypair, message),
  [],
  [passthrough]
);
```

Key and signature need a [V1 transaction](https://github.com/blueshift-gg/vector/blob/master/docs/protocol.md#transactions), which the SDK builds by default.

`passthrough` is what the account does. Creating an account, and everything else that is the same for every verifier, is in the [Vector Readme](https://github.com/blueshift-gg/vector#use-it).

## The prepared key

Expanding the public key costs about a million compute units. So it is done once: as Vector creates the account, this program returns the expanded key a polynomial at a time, and Vector stores it after the public key. `Verify` reads it there.

```text
Initialize(public key)    creates the account, and adds 8 polynomials
Initialize()              10 more: an account grows 10,240 bytes an instruction
Initialize()              the last 2, and the 64-byte hash of the public key
```

Nobody can store a wrong one. Every byte after the public key is this program's answer, computed onchain from the key the account's address commits to. The three can be sent apart, by anyone, and the account acts for no one until the last.

## This repository

```text
program/    the verifier: one `verify` function on solana-vector-verifier
sdk/        solana-vector-mldsa44-sdk: its address and lengths, which the program uses too
```

```sh
cargo build-sbf --arch v0 --manifest-path program/Cargo.toml
cargo test --workspace
```

The tests run this program with Vector's, through Vector's [test harness](https://github.com/blueshift-gg/vector/tree/master/crates/testing).

## License

[MIT](LICENSE)
