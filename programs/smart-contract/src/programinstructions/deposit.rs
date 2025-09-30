
use anchor_lang::{prelude::*, system_program::Transfer};
use crate::error ; 
use anchor_lang::system_program::{transfer}; 


#[account]
pub struct AccountDetails {
    pub owner: Pubkey,
    pub amount: u64,
    pub bump: u8,
    pub receiver: Pubkey,
    pub timeout: i64,
}


#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(init_if_needed  ,payer = signer , space = 32 + 32 + 4 + 4 + 4+  1 +8+8  , seeds=[b"Capsule"  ,  signer.key().as_ref()]  , bump )]
    pub deposit_account: Account<'info, AccountDetails>,
    pub receiver: SystemAccount<'info>,
    pub system_program: Program<'info, System>,
}




pub fn deposit(ctx: Context<Deposit>, amount: u64, timeout: i64) -> Result<()> {
        require!(
            ctx.accounts.signer.lamports() > amount,
            error::Error::NotEnoughbalance
        );
        ctx.accounts.deposit_account.owner = ctx.accounts.signer.key();
        ctx.accounts.deposit_account.bump = ctx.bumps.deposit_account;
        ctx.accounts.deposit_account.amount += amount;
        ctx.accounts.deposit_account.receiver = ctx.accounts.receiver.key();
        ctx.accounts.deposit_account.timeout = timeout;

        let context = CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            Transfer {
                from: ctx.accounts.signer.to_account_info(),
                to: ctx.accounts.deposit_account.to_account_info(),
            },
        );

        let _r = transfer(context, amount);

        Ok(())
    }