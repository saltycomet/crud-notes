use anchor_lang::prelude::*;

use crate::constants::*;

#[account]
#[derive(InitSpace)]
pub struct Note {
    pub note_id: u64,
    #[max_len(MAX_LEN)]
    pub data: String,
    pub authority: Pubkey,
}
