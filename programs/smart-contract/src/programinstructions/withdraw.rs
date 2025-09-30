
use anchor_lang::prelude::*;
use crate::error ; 
use crate::deposit::AccountDetails ; 

#[derive(Accounts)]

pub struct WithDrawal<'info> {
    #[account(mut)]
    pub receiver: Signer<'info>,
    #[account(mut , seeds=[b"Capsule"  ,  receiver.key().as_ref()] , bump)]
    pub deposit_account: Account<'info, AccountDetails>,
    pub system_program: Program<'info, System>,
}

pub fn withdraw(ctx: Context<WithDrawal>, amount: u64) -> Result<()> {
    
    let balance = ctx.accounts.deposit_account.get_lamports(); 

    require!(balance > amount , error::Error::NotEnoughbalance) ; 

    **ctx
        .accounts
        .deposit_account
        .to_account_info()
        .try_borrow_mut_lamports()? -= amount;
    **ctx
        .accounts
        .receiver
        .to_account_info()
        .try_borrow_mut_lamports()? += amount;

    Ok(())
}