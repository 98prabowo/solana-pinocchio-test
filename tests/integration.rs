use hello_solana::{hello::Hello, ID};
use litesvm::LiteSVM;
use litesvm_testing::prelude::*;
use solana_instruction::Instruction;
use solana_keypair::Keypair;
use solana_native_token::LAMPORTS_PER_SOL;
use solana_transaction::Transaction;

#[test]
fn test_integration_hello_world() {
    let (mut svm, payer) = setup();

    let tx = build_say_hello_tx(&svm, &payer);

    svm.send_transaction(tx)
        .demand_logs_contain("Hello from pinocchio!");
}

fn setup() -> (LiteSVM, Keypair) {
    let mut svm = LiteSVM::new();
    svm.add_program(
        ID.into(),
        include_bytes!(concat!(
            std::env!("CARGO_MANIFEST_DIR"),
            "/target/deploy/hello_solana.so"
        )),
    );

    let fee_payer = Keypair::new();
    svm.airdrop(&fee_payer.pubkey(), 1_000 * LAMPORTS_PER_SOL)
        .expect("Airdrop failed");

    (svm, fee_payer)
}

fn build_say_hello_tx(svm: &LiteSVM, payer: &Keypair) -> Transaction {
    let ix = Instruction {
        program_id: ID.into(),
        accounts: vec![],
        data: vec![*Hello::DISCRIMINATOR, 0],
    };

    Transaction::new_signed_with_payer(
        &[ix],
        Some(&payer.pubkey()),
        &[payer],
        svm.latest_blockhash(),
    )
}
