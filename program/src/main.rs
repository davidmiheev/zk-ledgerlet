#![no_main]

use ledgerlet::{batch_digest, validate_chain_batch, Block, ChainTip, LedgerState};

sp1_zkvm::entrypoint!(main);

pub fn main() {
    let initial_state = sp1_zkvm::io::read::<LedgerState>();
    let initial_tip = sp1_zkvm::io::read::<ChainTip>();
    let blocks = sp1_zkvm::io::read::<Vec<Block>>();

    let final_tip = validate_chain_batch(&initial_tip, &blocks)
        .unwrap_or_else(|error| panic!("invalid chain linkage: {:?}", error));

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
    sp1_zkvm::io::commit(&initial_tip);
    sp1_zkvm::io::commit(&final_state);
    sp1_zkvm::io::commit(&final_tip);
    sp1_zkvm::io::commit(&batch_digest(&blocks));
}
