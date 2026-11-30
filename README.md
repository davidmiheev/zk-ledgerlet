# zk-ledgerlet

Prove the ledgerlet state transition with a zkVM.

Part of a set of small Rust projects for learning how web3 works from the inside. This one is "Prove your toy chain with a zkVM".

| | |
|---|---|
| Area | Proofs |
| Effort | 2 weekends |
| Route | Shortest route (core mechanisms) |
| Status | In progress |

## What you build

Move the toy chain's state transition into a no_std guest program on SP1 or RISC Zero. Prove a batch of blocks and verify the proof on a testnet with a Solidity verifier, or in a Rust verifier.

## What you learn

The guest and host split, why RISC-V, cycle counts and precompiles, and what a validity rollup is.

## Crates

[sp1-sdk](https://github.com/succinctlabs/sp1), [sp1-zkvm](https://github.com/succinctlabs/sp1), [risc0-zkvm (alternative)](https://github.com/risc0/risc0), [alloy](https://github.com/alloy-rs/alloy).

## Read alongside

The SP1 docs and the proving races tracked on ethproofs.org.

## Done when

The verifier accepts the proof for a valid batch and rejects it after one transaction is changed.

## Notes

- Depends on the state transition in `ledgerlet` (https://github.com/davidmiheev/ledgerlet).
- Use testnet funds only for any on-chain verification.

## Proof encoding

The guest input is serialized in this order: initial `LedgerState`, initial `ChainTip`, then `Vec<Block>`. Its public values are serialized in this order:

1. initial `LedgerState`
2. initial `ChainTip`
3. final `LedgerState`
4. final `ChainTip`
5. batch digest as `[u8; 32]`

Failure exit codes are `2` for invalid chain linkage and `4` for an invalid ledger state transition. Exit code `1` is reserved for unexpected guest panics, and `3` is reserved by SP1 for invalid prover hints.

## Run

After installing the SP1 toolchain with `sp1up`:

```sh
cargo run --release -p ledgerlet-script -- execute
cargo run --release -p ledgerlet-script -- invalid
cargo run --release -p ledgerlet-script -- prove
cargo run --release -p ledgerlet-script -- invalid-proof
cargo run --release -p ledgerlet-script -- invalid-chain
cargo run --release -p ledgerlet-script -- invalid-chain-proof
```

`execute` runs the guest without generating a proof and prints the cycle count. `invalid` checks that a tampered transaction makes the guest reject the batch. `prove` generates and verifies a local Rust proof. `invalid-proof` checks that verification rejects a proof of the tampered batch. `invalid-chain` and `invalid-chain-proof` do the same checks after breaking the second block's parent link.

## Plan

See [PLAN.md](PLAN.md) for the milestones.
