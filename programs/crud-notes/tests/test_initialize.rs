use {
    anchor_lang::{
        prelude::Pubkey,
        solana_program::{instruction::Instruction, system_program},
        AccountDeserialize, InstructionData, ToAccountMetas,
    },
    litesvm::{types::TransactionResult, LiteSVM},
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::{versioned::VersionedTransaction, InstructionError, TransactionError},
    std::{assert_eq, println},
};

fn send(svm: &mut LiteSVM, instruction: Instruction, signer: &Keypair) -> TransactionResult {
    svm.expire_blockhash();
    let msg = Message::new_with_blockhash(
        &[instruction],
        Some(&signer.pubkey()),
        &svm.latest_blockhash(),
    );
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[signer]).unwrap();
    svm.send_transaction(tx)
}

#[test]
fn test_initialize() {
    let program_id = crud_notes::id();
    let payer = Keypair::new();
    let note_id: u64 = 12;
    let crud = Pubkey::find_program_address(
        &[
            crud_notes::constants::CRUD_SEED,
            payer.pubkey().as_ref(),
            note_id.to_le_bytes().as_ref(),
        ],
        &program_id,
    )
    .0;

    let mut svm = LiteSVM::new();
    let bytes = include_bytes!(concat!(
        env!("CARGO_TARGET_TMPDIR"),
        "/../deploy/crud_notes.so"
    ));

    svm.add_program(program_id, bytes).unwrap();
    svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();

    let instruction = Instruction::new_with_bytes(
        program_id,
        &crud_notes::instruction::CreateNote {
            note_id: 12,
            data: String::from("Some cool bytes"),
        }
        .data(),
        crud_notes::accounts::CreateNote {
            authority: payer.pubkey(),
            system_program: system_program::ID,
            note: crud,
        }
        .to_account_metas(None),
    );
    let res = send(&mut svm, instruction, &payer);
    println!("{:#?}", res);
    assert!(res.is_ok());

    let raw_account = svm
        .get_account(&crud)
        .expect(&"Note note found");
    let mut data_slise: &[u8] = &raw_account.data;
    let note_account = crud_notes::state::Note::try_deserialize(&mut data_slise)
        .expect(&"Deserialization error of Note");

    assert_eq!(note_account.note_id, note_id);
    assert_eq!(note_account.data, String::from("Some cool bytes"));
    assert_eq!(note_account.authority, payer.pubkey());

    let instruction = Instruction::new_with_bytes(
        program_id,
        &crud_notes::instruction::UpdateNote {
            _note_id: 12,
            data: String::from("dawg"),
        }
        .data(),
        crud_notes::accounts::RemoveNote {
            authority: payer.pubkey(),
            note: crud,
        }
        .to_account_metas(None),
    );
    let res = send(&mut svm, instruction, &payer);
    println!("{:#?}", res);
    assert!(res.is_ok());

    let raw_account = svm
        .get_account(&crud)
        .expect(&"Note note found");
    let mut data_slise: &[u8] = &raw_account.data;
    let note_account = crud_notes::state::Note::try_deserialize(&mut data_slise)
        .expect(&"Deserialization error of Note");

    assert_eq!(note_account.note_id, note_id);
    assert_eq!(note_account.data, String::from("dawg"));
    assert_eq!(note_account.authority, payer.pubkey());

    let instruction = Instruction::new_with_bytes(
        program_id,
        &crud_notes::instruction::RemoveNote { _note_id: 12 }.data(),
        crud_notes::accounts::RemoveNote {
            authority: payer.pubkey(),
            note: crud,
        }
        .to_account_metas(None),
    );
    let res = send(&mut svm, instruction, &payer);
    println!("{:#?}", res);
    assert!(res.is_ok());

    let raw_account = svm.get_account(&crud);
    assert_eq!(raw_account, None);
}

#[test]
fn unauthorized() {
    let program_id = crud_notes::id();
    let payer = Keypair::new();
    let user1 = Keypair::new();
    let note_id: u64 = 12;
    let crud = Pubkey::find_program_address(
        &[
            crud_notes::constants::CRUD_SEED,
            payer.pubkey().as_ref(),
            note_id.to_le_bytes().as_ref(),
        ],
        &program_id,
    )
    .0;
    let mut svm = LiteSVM::new();
    let bytes = include_bytes!(concat!(
        env!("CARGO_TARGET_TMPDIR"),
        "/../deploy/crud_notes.so"
    ));
    svm.add_program(program_id, bytes).unwrap();
    svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();
    svm.airdrop(&user1.pubkey(), 1_000_000_000).unwrap();

    let instruction = Instruction::new_with_bytes(
        program_id,
        &crud_notes::instruction::CreateNote {
            note_id: 12,
            data: String::from("Some cool bytes"),
        }
        .data(),
        crud_notes::accounts::CreateNote {
            authority: payer.pubkey(),
            system_program: system_program::ID,
            note: crud,
        }
        .to_account_metas(None),
    );

    let res = send(&mut svm, instruction, &payer);
    println!("{:#?}", res);
    assert!(res.is_ok());

    let raw_account = svm
        .get_account(&crud)
        .expect(&"Note note found");

    let mut data_slise: &[u8] = &raw_account.data;
    let note_account = crud_notes::state::Note::try_deserialize(&mut data_slise)
        .expect(&"Deserialization error of Note");

    assert_eq!(note_account.note_id, note_id);
    assert_eq!(note_account.data, String::from("Some cool bytes"));
    assert_eq!(note_account.authority, payer.pubkey());

    let instruction = Instruction::new_with_bytes(
        program_id,
        &crud_notes::instruction::UpdateNote {
            _note_id: 12,
            data: String::from("dawg"),
        }
        .data(),
        crud_notes::accounts::UpdateNote {
            authority: user1.pubkey(),
            note: crud,
        }
        .to_account_metas(None),
    );

    let res = send(&mut svm, instruction, &user1);
    println!("{:#?}", res);

    assert_eq!(
        res.unwrap_err().err,
        TransactionError::InstructionError(
            0,
            InstructionError::Custom(anchor_lang::error::ErrorCode::ConstraintSeeds as u32)
        ),
    );
}
