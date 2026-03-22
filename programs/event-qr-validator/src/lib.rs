use anchor_lang::prelude::*;

declare_id!("DjPDSRdE2vd6ssWp2M3a2hEwoMBRwes1FDsbHAaSXJ12");

#[program]
pub mod event_qr_validator {
    use super::*;

    pub fn initialize_event(ctx: Context<InitializeEvent>, event_id: u64, price: u64) -> Result<()> {
        let event = &mut ctx.accounts.event_pda;
        event.authority = ctx.accounts.authority.key();
        event.event_id = event_id;
        event.price = price;
        event.is_active = true;
        event.bump = ctx.bumps.event_pda;
        Ok(())
    }

    pub fn validate_ticket(ctx: Context<ValidateTicket>, ticket_id: String, event_id: u64) -> Result<()> {
        let ticket_log = &mut ctx.accounts.ticket_log;
        let event = &ctx.accounts.event_pda;

        require!(event.is_active, ErrorCode::EventNotActive);
        require!(event.authority == ctx.accounts.authority.key(), ErrorCode::Unauthorized);
        require!(!ticket_log.is_used, ErrorCode::TicketAlreadyUsed);

        ticket_log.is_used = true;
        ticket_log.validated_at = Clock::get()?.unix_timestamp;

        msg!("Ticket {} validado para evento {} (ID: {})", ticket_id, event.key(), event.event_id);

        Ok(())
    }

    pub fn update_price(ctx: Context<UpdatePrice>, event_id: u64, new_price: u64) -> Result<()> {
        let event = &mut ctx.accounts.event_pda;
        require!(event.authority == ctx.accounts.authority.key(), ErrorCode::Unauthorized);
        event.price = new_price;
        msg!("Precio actualizado a {} lamports para evento {}", new_price, event.event_id);
        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(event_id: u64)]
pub struct InitializeEvent<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + EventConfig::INIT_SPACE,
        seeds = [b"event", authority.key().as_ref(), &event_id.to_le_bytes()],
        bump
    )]
    pub event_pda: Account<'info, EventConfig>,
    
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(ticket_id: String, event_id: u64)]
pub struct ValidateTicket<'info> {
    #[account(
        init_if_needed,
        payer = authority,
        space = 8 + TicketLog::INIT_SPACE,
        seeds = [b"ticket", event_pda.key().as_ref(), ticket_id.as_bytes()],
        bump
    )]
    pub ticket_log: Account<'info, TicketLog>,

    #[account(
        seeds = [b"event", authority.key().as_ref(), &event_id.to_le_bytes()],
        bump = event_pda.bump
    )]
    pub event_pda: Account<'info, EventConfig>,

    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(event_id: u64)]
pub struct UpdatePrice<'info> {
    #[account(
        mut,
        seeds = [b"event", authority.key().as_ref(), &event_id.to_le_bytes()],
        bump = event_pda.bump
    )]
    pub event_pda: Account<'info, EventConfig>,
    
    pub authority: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct EventConfig {
    pub authority: Pubkey,
    pub event_id: u64,
    pub price: u64,
    pub is_active: bool,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct TicketLog {
    pub is_used: bool,
    pub validated_at: i64,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Ticket already used")]
    TicketAlreadyUsed,
    #[msg("Event is not active")]
    EventNotActive,
    #[msg("Unauthorized")]
    Unauthorized,
}