#![no_std]

use pinocchio::{
    account_info::AccountInfo, entrypoint, nostd_panic_handler, program_error::ProgramError, pubkey::Pubkey, ProgramResult
};
use pinocchio_pubkey::declare_id;

use crate::hello::Hello;

declare_id!("GwiNVUNS55GB38Bc2hEpW1iaXCvoPe9BEdrXjs7D6pVg");

entrypoint!(process_instruction);
nostd_panic_handler!();

pub mod hello;

fn process_instruction(
    program_id: &Pubkey,
    _accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    match instruction_data.split_first() {
        Some((Hello::DISCRIMINATOR, _)) => Hello::try_from(program_id)?.process(),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}

#[cfg(test)]
mod hello_test {
    use super::*;

    #[test]
    fn test_hello_world() {
        let res = process_instruction(&ID, &[], &[0, 1, 2, 3]);
        assert!(res.is_ok(), "Expected successful execution");
    }

    #[test]
    fn test_invalid_instruction() {
        let res = process_instruction(&ID, &[], &[1]);
        assert!(res.is_err(), "Expected error for invalid instruction");
        assert_eq!(res.unwrap_err(), ProgramError::InvalidInstructionData);
    }
}
