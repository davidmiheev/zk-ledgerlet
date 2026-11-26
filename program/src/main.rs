#![no_main]

use ledgerlet::{batch_digest, Block, LedgerState};

sp1_zkvm::entrypoint!(main);

pub fn main() {
    let initial_state = sp1_zkvm::io::read::<LedgerState>();
    let blocks = sp1_zkvm::io::read::<Vec<Block>>();

    let mut final_state = initial_state.clone();
    for block in &blocks {
        final_state = final_state.apply_block(block).unwrap_or_else(|error| {
            panic!(
                "invalid block at height {}: {:?}",
                block.header.height, error
            )
        });
    }

    sp1_zkvm::io::commit(&initial_state);
    sp1_zkvm::io::commit(&final_state);
    sp1_zkvm::io::commit(&batch_digest(&blocks));
}
