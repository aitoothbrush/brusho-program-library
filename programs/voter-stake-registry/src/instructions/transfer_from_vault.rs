use crate::state::*;
use anchor_lang::prelude::*;
use anchor_spl::token::{Token, TokenAccount};
use circuit_breaker::cpi::accounts::TransferV0;
use circuit_breaker::cpi::transfer_v0;
use circuit_breaker::AccountWindowedCircuitBreakerV0;
use circuit_breaker::CircuitBreaker;
use circuit_breaker::TransferArgsV0;

#[derive(Accounts)]
pub struct TransferFromVault<'info> {
    #[account(
        has_one = realm_authority,
    )]
    pub registrar: AccountLoader<'info, Registrar>,

    pub realm_authority: Signer<'info>,

    #[account(
        mut,
        token::authority = circuit_breaker,
        token::mint = registrar.load()?.governing_token_mint,
    )]
    pub vault: Box<Account<'info, TokenAccount>>,

    #[account(
        mut,
        seeds = ["account_windowed_breaker".as_bytes(), vault.key().as_ref()],
        seeds::program = circuit_breaker_program.key(),
        bump = circuit_breaker.bump_seed,
    )]
    pub circuit_breaker: Box<Account<'info, AccountWindowedCircuitBreakerV0>>,

    #[account(
        mut,
        token::mint = vault.mint,
    )]
    pub destination: Box<Account<'info, TokenAccount>>,

    pub circuit_breaker_program: Program<'info, CircuitBreaker>,

    pub token_program: Program<'info, Token>,
}

pub fn transfer_from_vault(ctx: Context<TransferFromVault>, amount: u64) -> Result<()> {
    let registrar = &ctx.accounts.registrar.load()?;

    transfer_v0(
        CpiContext::new_with_signer(
            ctx.accounts.circuit_breaker_program.to_account_info(),
            TransferV0 {
                from: ctx.accounts.vault.to_account_info(),
                to: ctx.accounts.destination.to_account_info(),
                owner: ctx.accounts.registrar.to_account_info(),
                circuit_breaker: ctx.accounts.circuit_breaker.to_account_info(),
                token_program: ctx.accounts.token_program.to_account_info(),
            },
            &[registrar_seeds!(registrar)],
        ),
        TransferArgsV0 {
            amount,
        },
    )?;

    Ok(())
}
