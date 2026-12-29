pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("DgvFs17hzoUtzgaFTciKZkk4fbMkrZGzk7hDBqEGrjXC");

#[program]
pub mod crud_notes {
    use super::*;

    pub fn create_note(ctx: Context<CreateNote>, note_id: u64, data: String) -> Result<()> {
        crate::instructions::handle_create_note(ctx, note_id, data)
    }

    pub fn update_note(ctx: Context<UpdateNote>, _note_id: u64, data: String) -> Result<()> {
        crate::instructions::handle_update_note(ctx, data)
    }

    pub fn remove_note(ctx: Context<RemoveNote>, _note_id: u64) -> Result<()> {
        crate::instructions::handle_remove_note(ctx)
    }
}
