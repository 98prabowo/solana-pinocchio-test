use pinocchio::{program_error::ProgramError, pubkey::Pubkey, ProgramResult};
use pinocchio_log::log;

pub struct Hello<'a> {
    pub program_id: &'a Pubkey,
}

impl<'a> TryFrom<&'a Pubkey> for Hello<'a> {
    type Error = ProgramError;

    fn try_from(program_id: &'a Pubkey) -> Result<Self, Self::Error> {
        Ok(Self { program_id })
    }
}

impl<'a> Hello<'a> {
    pub const DISCRIMINATOR: &'a u8 = &0;

    pub fn process(&self) -> ProgramResult {
        log!("Hello from pinocchio! {}", self.program_id);
        Ok(())
    }
}
