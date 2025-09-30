
use anchor_lang::{error_code} ; 


#[error_code]
pub enum  Error {
    
    #[msg("Not authorise as a Signer")]
    NotAuthorised = 402 , 
    #[msg("Not Enogh balance")]
    NotEnoughbalance = 300 , 
    #[msg("Time not passed")]
    TimeOut ,

    #[msg("You are not the receiver")] 
    NotReciver
}