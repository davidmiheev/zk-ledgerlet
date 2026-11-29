use ed25519_dalek::{Signer, SigningKey};
use ledgerlet::{batch_digest, Account, Block, ChainTip, LedgerState, Transaction};
use sp1_sdk::prelude::*;
use sp1_sdk::{ProverClient, SP1PublicValues, SP1VerificationError};
use std::env;

const ELF: Elf = include_elf!("ledgerlet-program");
const EXIT_INVALID_CHAIN: u32 = 2;
const EXIT_INVALID_TRANSITION: u32 = 3;

fn signing_key(byte: u8) -> SigningKey {
    SigningKey::from_bytes(&[byte; 32])
}

fn signed_transfer(from: &SigningKey, to: &SigningKey, amount: u64, nonce: u64) -> Transaction {
    let mut transaction = Transaction {
        from: from.verifying_key().to_bytes(),
        to: to.verifying_key().to_bytes(),
        amount,
        nonce,
        signature: [0; 64],
    };
    transaction.signature = from.sign(&transaction.signing_bytes()).to_bytes();
    transaction
}

fn fixture() -> (LedgerState, Vec<Block>) {
    let alice = signing_key(1);
    let bob = signing_key(2);
    let carol = signing_key(3);

    let mut initial_state = LedgerState::default();
    initial_state.accounts.insert(
        alice.verifying_key().to_bytes(),
        Account::new(alice.verifying_key().to_bytes(), 100),
    );

    let first = Block::new([0; 32], 1, 1, vec![signed_transfer(&alice, &bob, 30, 1)]);
    let second = Block::new(
        first.hash(),
        2,
        2,
        vec![
            signed_transfer(&alice, &carol, 10, 2),
            signed_transfer(&bob, &carol, 5, 1),
        ],
    );

    (initial_state, vec![first, second])
}

fn expected_final_state() -> LedgerState {
    let alice = signing_key(1).verifying_key().to_bytes();
    let bob = signing_key(2).verifying_key().to_bytes();
    let carol = signing_key(3).verifying_key().to_bytes();

    let mut state = LedgerState::default();
    state.accounts.insert(
        alice,
        Account {
            public_key: alice,
            balance: 60,
            nonce: 2,
        },
    );
    state.accounts.insert(
        bob,
        Account {
            public_key: bob,
            balance: 25,
            nonce: 1,
        },
    );
    state.accounts.insert(
        carol,
        Account {
            public_key: carol,
            balance: 15,
            nonce: 0,
        },
    );
    state
}

fn write_stdin(initial_state: &LedgerState, initial_tip: &ChainTip, blocks: &[Block]) -> SP1Stdin {
    let mut stdin = SP1Stdin::new();
    stdin.write(initial_state);
    stdin.write(initial_tip);
    stdin.write(&blocks.to_vec());
    stdin
}

fn check_public_values(
    public_values: &mut SP1PublicValues,
    initial_state: &LedgerState,
    initial_tip: &ChainTip,
    expected_final_state: &LedgerState,
    expected_final_tip: &ChainTip,
    expected_batch_digest: &[u8; 32],
) {
    let committed_initial_state = public_values.read::<LedgerState>();
    let committed_initial_tip = public_values.read::<ChainTip>();
    let committed_final_state = public_values.read::<LedgerState>();
    let committed_final_tip = public_values.read::<ChainTip>();
    let committed_batch_digest = public_values.read::<[u8; 32]>();

    assert_eq!(&committed_initial_state, initial_state);
    assert_eq!(&committed_initial_tip, initial_tip);
    assert_eq!(&committed_final_state, expected_final_state);
    assert_eq!(&committed_final_tip, expected_final_tip);
    assert_eq!(&committed_batch_digest, expected_batch_digest);
}

#[tokio::main]
async fn main() {
    sp1_sdk::utils::setup_logger();

    let mode = env::args().nth(1).unwrap_or_else(|| "execute".to_string());
    let (initial_state, mut blocks) = fixture();
    let initial_tip = ChainTip::empty();
    let invalid_transaction = mode == "invalid" || mode == "invalid-proof";
    let invalid_chain = mode == "invalid-chain" || mode == "invalid-chain-proof";

    if invalid_transaction {
        blocks[0].transactions[0].amount += 1;
        blocks[0] = Block::new(
            blocks[0].header.parent_hash,
            blocks[0].header.height,
            blocks[0].header.timestamp,
            blocks[0].transactions.clone(),
        );
        blocks[1].header.parent_hash = blocks[0].hash();
    }
    if invalid_chain {
        blocks[1].header.parent_hash = [9; 32];
    }

    let stdin = write_stdin(&initial_state, &initial_tip, &blocks);
    let client = ProverClient::builder().cpu().build().await;

    if invalid_transaction || invalid_chain {
        let expected_exit_code = if invalid_chain {
            EXIT_INVALID_CHAIN
        } else {
            EXIT_INVALID_TRANSITION
        };
        if mode == "invalid" || mode == "invalid-chain" {
            let (_, report) = client.execute(ELF, stdin).await.unwrap();
            if report.exit_code != u64::from(expected_exit_code) {
                panic!(
                    "tampered batch failed with exit code {}, expected {expected_exit_code}",
                    report.exit_code
                );
            }
            println!(
                "tampered batch rejected with expected guest exit code {} after {} cycles",
                report.exit_code,
                report.total_instruction_count()
            );
        } else {
            let pk = client.setup(ELF).await.unwrap();
            let proof = client.prove(&pk, stdin).core().await.unwrap();
            match client.verify(&proof, pk.verifying_key(), None) {
                Ok(_) => panic!("tampered batch proof unexpectedly verified"),
                Err(SP1VerificationError::UnexpectedExitCode(code))
                    if code == expected_exit_code =>
                {
                    println!("tampered batch proof rejected with expected guest exit code {code}")
                }
                Err(error) => panic!("tampered batch failed for an unexpected reason: {error}"),
            }
        }
        return;
    }

    let expected_final_state = expected_final_state();
    let expected_final_tip = ChainTip {
        block_hash: blocks.last().expect("fixture has blocks").hash(),
        height: 2,
    };
    let expected_batch_digest = batch_digest(&blocks);

    match mode.as_str() {
        "execute" => {
            let (mut public_values, report) = client.execute(ELF, stdin).await.unwrap();
            assert_eq!(report.exit_code, 0, "valid batch panicked in guest");
            check_public_values(
                &mut public_values,
                &initial_state,
                &initial_tip,
                &expected_final_state,
                &expected_final_tip,
                &expected_batch_digest,
            );
            println!(
                "executed valid batch with {} cycles; batch digest 0x{}",
                report.total_instruction_count(),
                hex::encode(expected_batch_digest)
            );
        }
        "prove" => {
            let pk = client.setup(ELF).await.unwrap();
            let mut proof = client.prove(&pk, stdin).core().await.unwrap();
            check_public_values(
                &mut proof.public_values,
                &initial_state,
                &initial_tip,
                &expected_final_state,
                &expected_final_tip,
                &expected_batch_digest,
            );
            client
                .verify(&proof, pk.verifying_key(), None)
                .expect("proof verification failed");
            println!("generated and verified proof for valid batch");
        }
        other => {
            eprintln!(
                "unknown mode {other:?}; expected execute, prove, invalid, invalid-proof, invalid-chain, or invalid-chain-proof"
            );
            std::process::exit(2);
        }
    }
}
