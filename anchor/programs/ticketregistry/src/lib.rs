use anchor_lang::prelude::*;
pub mod instructions;
pub mod state;
pub mod errors;
use instructions::*;

declare_id!("JAVuBXeBZqXNtS73azhBDAoYaaAFfo4gWXoZe2e7Jf8H");

#[program]
pub mod ticketregistry {
    

    use super::*;

    pub fn initialize(ctx: Context<Initialize>,name:String,description:String,ticket_price:u64,available_tickets:u64,start_date:i64)->Result<()>{
        _initialize(ctx, name, description, ticket_price, available_tickets, start_date)
    }

    pub fn buy(ctx:Context<BuyContext>)->Result<()>{
_buy(ctx)
    }
    pub fn withdraw(ctx:Context<WithdrawContext>,amount:u64)->Result<()>{
        _withdraw(ctx, amount)
        
    }
}

