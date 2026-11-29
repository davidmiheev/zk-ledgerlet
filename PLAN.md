# Plan: Prove your toy chain with a zkVM

Area: Proofs. Effort: 2 weekends (a weekend is about 12 to 16 hours). On the shortest route.

## Goal

Move the toy chain's state transition into a no_std guest program on SP1 or RISC Zero. Prove a batch of blocks and verify the proof on a testnet with a Solidity verifier, or in a Rust verifier.

## Milestones

- [x] Extract `ledgerlet`'s state transition function into a no_std crate that both the host and the guest use.
- [x] Choose SP1 or RISC Zero and set up the guest and host crates.
- [x] Run the guest in execution mode only and record the cycle count for a batch of blocks.
- [x] Generate a proof for the batch.
- [x] Verify the proof with a Rust verifier.
- [ ] Optional: verify on a testnet with a Solidity verifier.
- [x] Negative test: change one transaction and confirm that verification fails.
- [x] Validate that batch blocks extend an initial chain tip in order.

## Done when

The verifier accepts the proof for a valid batch and rejects it after one transaction is changed.

## Crates

- [sp1-sdk](https://github.com/succinctlabs/sp1)
- [sp1-zkvm](https://github.com/succinctlabs/sp1)
- [risc0-zkvm (alternative)](https://github.com/risc0/risc0)
- [alloy](https://github.com/alloy-rs/alloy)

## Read alongside

The SP1 docs and the proving races tracked on ethproofs.org.

## Notes

- Depends on the state transition in `ledgerlet` (https://github.com/davidmiheev/ledgerlet).
- Use testnet funds only for any on-chain verification.

## Log

Write down what surprised you, what broke and what you would change.

- 2026-11-26: the two-block/three-transaction fixture executes in 395,390 SP1 cycles. Use `cargo run --release`; debug-mode host execution is dramatically slower.
- 2026-11-26: valid core proof generation and Rust verification succeeded in about 56 seconds on this VM; the prover process peaked around 11 GiB RSS. A proof for a batch with one amount changed was rejected with `Unexpected exit code: 3`.
- 2026-11-30: chain validation rejects a broken parent link after 21,537 execution cycles, and verification rejects its proof with `Unexpected exit code: 2`. The transaction-tampered batch rejects after 126,030 cycles with exit code `3`.
