use anchor_lang::prelude::*;

use crate::constants::*;
use crate::error;
use crate::state::*;

#[derive(Accounts)]
#[instruction(note_id: u64)]
pub struct RemoveNote<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        close = authority,
        has_one = authority @ error::ErrorCode::Unauthorized,
        seeds = [
            CRUD_SEED,
            authority.key().as_ref(),
            note_id.to_le_bytes().as_ref(),
        ],
        bump,
    )]
    pub note: Account<'info, Note>,
}

pub fn handle_remove_note(_ctx: Context<RemoveNote>) -> Result<()> {
    Ok(())
}
