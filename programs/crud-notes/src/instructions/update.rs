use anchor_lang::prelude::*;

use crate::constants::*;
use crate::error;
use crate::state::*;

#[derive(Accounts)]
#[instruction(note_id: u64)]
pub struct UpdateNote<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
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

pub fn handle_update_note(ctx: Context<UpdateNote>, data: String) -> Result<()> {
    require!(
        data.len() as u64 <= MAX_LEN,
        error::ErrorCode::TooMuchSymbols
    );

    let note = &mut ctx.accounts.note;
    note.data = data;
    Ok(())
}
