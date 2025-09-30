use anchor_lang::prelude::*;
use crate::error ; 
use crate::deposit::AccountDetails ; 



#[derive(Accounts)]
pub struct TimeoutWithDrawal<'info> {
    #[account(mut)]
    pub owner: SystemAccount<'info>,
    #[account(mut , seeds=[b"Capsule"  ,  owner.key().as_ref()] , bump)]
    pub deposit_account: Account<'info, AccountDetails>,
    #[account(mut)]
    pub reciver: SystemAccount<'info>,
}

pub fn timeoutwithrdrawals(ctx: Context<TimeoutWithDrawal>) -> Result<()> {
    let reciver = Pubkey::new_from_array(ctx.accounts.deposit_account.receiver.to_bytes());

    require!(
        reciver == ctx.accounts.reciver.key(),
        error::Error::NotReciver
    );

    let currentime = Clock::get().unwrap();
    let withdrawl_time = ctx.accounts.deposit_account.timeout;

    require!(
        currentime.unix_timestamp > withdrawl_time,
        error::Error::TimeOut
    );

    let _r = ctx
        .accounts
        .deposit_account
        .close(ctx.accounts.reciver.to_account_info());

    Ok(())
}