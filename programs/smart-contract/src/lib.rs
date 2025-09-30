use anchor_lang::prelude::*;
use anchor_lang::solana_program::sysvar::{Sysvar};
use crate::programinstructions::*; 

pub mod error;
pub mod programinstructions;

declare_id!("9aPcpesCVPhCjv43Qs5ehQZb5NfSnRbcr2E4AjFUXSK8");

#[program]
pub mod smart_contract {
    use super::*;

    pub fn deposit_call(ctx: Context<Deposit>, amount: u64, timeout: i64) -> Result<()> {
        return  deposit(ctx, amount, timeout) ;
    }

    pub fn withdraw_call(ctx: Context<WithDrawal>, amount: u64) -> Result<()> {
        
        return  withdraw(ctx , amount);
    }


    pub fn change_owner_call(ctx : Context<ChangeOwner> ) -> Result<()>{
        return  change_owner(ctx);
    }


    pub fn timeoutwithrdrawals_call(ctx: Context<TimeoutWithDrawal>) -> Result<()> {
        return timeoutwithrdrawals(ctx) ; 
    }
}

