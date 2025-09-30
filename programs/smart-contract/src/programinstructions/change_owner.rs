use anchor_lang::prelude::*;
use crate::error ; 
use crate::deposit::AccountDetails ; 


#[derive(Accounts)]
pub struct  ChangeOwner<'info>{
    #[account(mut)]
    pub owner  : Signer<'info> ,
    #[account(mut , seeds=[b"Capsule"  ,  owner.key().as_ref()] , bump)]
    pub deposit_account: Account<'info, AccountDetails>,
    pub new_reciver  : SystemAccount<'info> , 
    pub system_program: Program<'info, System>,
}

pub fn change_owner(ctx : Context<ChangeOwner> ) -> Result<()>{
    let key = ctx.accounts.deposit_account.owner.key(); 
    require!(ctx.accounts.owner.key() == key , error::Error::NotAuthorised) ; 
    ctx.accounts.deposit_account.owner = ctx.accounts.new_reciver.key(); 
    Ok(())
}