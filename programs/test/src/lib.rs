use anchor_lang::prelude::*;

declare_id!("9FamNEn37AsErotyQFr8jWkNSNMJRRx42hwGgbu8egWS");

#[program]
pub mod test {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
