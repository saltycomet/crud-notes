use anchor_lang::prelude::*;

use crate::constants::*;
use crate::error;
use crate::state::*;

#[derive(Accounts)]
#[instruction(note_id: u64)]
pub struct CreateNote<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = 8 + Note::INIT_SPACE,
        seeds = [
            CRUD_SEED,
            authority.key().as_ref(),
            note_id.to_le_bytes().as_ref(),
        ],
        bump,
    )]
    pub note: Account<'info, Note>,
    pub system_program: Program<'info, System>,
}

pub fn handle_create_note(ctx: Context<CreateNote>, note_id: u64, data: String) -> Result<()> {
    require!(
        data.len() as u64 <= MAX_LEN,
        error::ErrorCode::TooMuchSymbols
    );

    let note = &mut ctx.accounts.note;
    note.authority = ctx.accounts.authority.key();
    note.note_id = note_id;
    note.data = data;
    Ok(())
}
