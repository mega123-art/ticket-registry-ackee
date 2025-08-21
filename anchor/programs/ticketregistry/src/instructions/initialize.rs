use anchor_lang::prelude::*;

use crate::{errors::TicketRegistryError, state::{Event, Max_Description_len, Max_name_len}};

pub fn _initialize(ctx:Context<Initialize>,name:String,description:String,ticket_price:u64,available_tickets:u64,start_date:i64)->Result<()>{
let event=&mut ctx.accounts.event;
require!(name.len()<=Max_name_len,
TicketRegistryError::NameTooLong);
event.name=name;
require!(
    description.len()<=Max_Description_len,
    TicketRegistryError::DescriptionTooLong
);
  event.description = description;
  require!(available_tickets>0,
TicketRegistryError::AvailableTicketsTooLow);
event.available_tickets=available_tickets;
require!(
  start_date>Clock::get()?.unix_timestamp,
  TicketRegistryError::StartDateInThePast
);
event.start_date = start_date;
 event.ticket_price = ticket_price;
    event.event_organizer = ctx.accounts.event_organizer.key();
Ok(())

}
#[derive(Accounts)]
#[instruction(name:String)]
pub struct Initialize<'info>{
#[account(mut)]
pub event_organizer:Signer<'info>,
#[account(init,
payer=event_organizer,
space=8+Event::INIT_SPACE,
seeds=[b"event",name.as_bytes(),event_organizer.key().as_ref()],
bump)]
pub event:Account<'info,Event>,
pub system_program:Program<'info,System>
}