#![no_main]

use ledgerlet::{batch_digest, validate_chain_batch, Block, ChainTip, LedgerState};
use sp1_zkvm::syscalls::syscall_halt;

sp1_zkvm::entrypoint!(main);

const EXIT_INVALID_CHAIN: u8 = 2;
const EXIT_INVALID_TRANSITION: u8 = 4;

pub fn main() {
    let initial_state = sp1_zkvm::io::read::<LedgerState>();
    let initial_tip = sp1_zkvm::io::read::<ChainTip>();
    let blocks = sp1_zkvm::io::read::<Vec<Block>>();

    let final_tip = validate_chain_batch(&initial_tip, &blocks).unwrap_or_else(|_| {
        sp1_zkvm::io::write(2, b"invalid chain linkage\n");
        syscall_halt(EXIT_INVALID_CHAIN)
    });

    let mut final_state = initial_state.clone();
    for block in &blocks {
        final_state = final_state.apply_block(block).unwrap_or_else(|_| {
            sp1_zkvm::io::write(2, b"invalid ledger state transition\n");
            syscall_halt(EXIT_INVALID_TRANSITION)
        });
    }

    sp1_zkvm::io::commit(&initial_state);
    sp1_zkvm::io::commit(&initial_tip);
    sp1_zkvm::io::commit(&final_state);
    sp1_zkvm::io::commit(&final_tip);
    sp1_zkvm::io::commit(&batch_digest(&blocks));
}
