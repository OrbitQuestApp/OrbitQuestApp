//! Módulo points: saldo en la PDA `Member` (D2, D3). No son tokens SPL.

use anchor_lang::prelude::*;

use crate::{constants::*, error::OqError, events::*, state::*, utils::*};

// ============================================================ sync_points
#[derive(Accounts)]
#[instruction(wallet: Pubkey)]
pub struct SyncPoints<'info> {
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(seeds = [ORG_SEED, org.org_id.as_ref()], bump = org.bump)]
    pub org: Account<'info, Organization>,
    #[account(
        mut,
        seeds = [PROG_SEED, org.key().as_ref(), program.prog_id.as_ref()],
        bump = program.bump
    )]
    pub program: Account<'info, ProgramState>,
    #[account(
        mut,
        seeds = [GRANT_SEED, program.key().as_ref(), issuer.key().as_ref()],
        bump = grant.bump
    )]
    pub grant: Account<'info, IssuerGrant>,
    pub issuer: Signer<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    /// D29: `wallet` llega como argumento; la wallet no firma el sync.
    #[account(
        init_if_needed, payer = payer, space = 8 + Member::INIT_SPACE,
        seeds = [MEMBER_SEED, program.key().as_ref(), wallet.as_ref()], bump
    )]
    pub member: Account<'info, Member>,
    pub system_program: Program<'info, System>,
}

pub fn handle_sync_points(mut ctx: Context<SyncPoints>, wallet: Pubkey, new_total: u64) -> Result<()> {
    let program_key = ctx.accounts.program.key();
    let member_bump = ctx.bumps.member;
    let a = &mut ctx.accounts;

    // init_if_needed: Anchor no valida los campos internos de una cuenta existente.
    if a.member.wallet == Pubkey::default() {
        a.member.program = program_key;
        a.member.wallet = wallet;
        a.member.bump = member_bump;
    }

    require_operational(&a.config, &a.org, &a.program)?;
    require!(a.program.points_enabled, OqError::PointsDisabled);
    let ts = now()?;
    check_grant_active(&a.grant, ts)?;
    require!(a.grant.points_allowed, OqError::PointsNotAllowed);
    roll_period(&mut a.grant, ts)?;
    require!(
        new_total >= a.member.synced_total,
        OqError::NonMonotonicTotal
    );
    let delta = sub(new_total, a.member.synced_total)?;
    require!(delta <= a.grant.max_points_per_sync, OqError::SyncTooLarge);
    let used = add(a.grant.points_used_in_period, delta)?;
    require!(used <= a.grant.points_cap_per_period, OqError::PointsCapExceeded);

    a.member.balance = add(a.member.balance, delta)?;
    a.member.synced_total = new_total;
    a.member.last_activity_ts = ts;
    a.program.total_released = add(a.program.total_released, delta)?;
    a.grant.points_used_in_period = used;

    emit!(PointsSynced {
        program: program_key,
        wallet,
        delta,
        new_total
    });
    Ok(())
}

// ============================================================ redeem
#[derive(Accounts)]
pub struct Redeem<'info> {
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(seeds = [ORG_SEED, org.org_id.as_ref()], bump = org.bump)]
    pub org: Account<'info, Organization>,
    #[account(
        mut,
        seeds = [PROG_SEED, org.key().as_ref(), program.prog_id.as_ref()],
        bump = program.bump
    )]
    pub program: Account<'info, ProgramState>,
    #[account(
        mut,
        seeds = [MEMBER_SEED, program.key().as_ref(), wallet.key().as_ref()],
        bump = member.bump
    )]
    pub member: Account<'info, Member>,
    /// La wallet Privy del usuario en este programa.
    pub wallet: Signer<'info>,
}

pub fn handle_redeem(mut ctx: Context<Redeem>, amount: u64, redemption_id: [u8; 16]) -> Result<()> {
    let a = &mut ctx.accounts;
    require_operational(&a.config, &a.org, &a.program)?;
    require!(amount > 0, OqError::InvalidParams);
    require!(a.member.balance >= amount, OqError::InsufficientBalance);

    a.member.balance = sub(a.member.balance, amount)?;
    a.member.total_redeemed = add(a.member.total_redeemed, amount)?;
    a.program.total_redeemed = add(a.program.total_redeemed, amount)?;
    a.member.last_activity_ts = now()?;

    emit!(Redeemed {
        program: a.program.key(),
        wallet: a.wallet.key(),
        amount,
        redemption_id
    });
    Ok(())
}

// ============================================================ expire_member
#[derive(Accounts)]
pub struct ExpireMember<'info> {
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(seeds = [ORG_SEED, org.org_id.as_ref()], bump = org.bump)]
    pub org: Account<'info, Organization>,
    #[account(
        mut,
        seeds = [PROG_SEED, org.key().as_ref(), program.prog_id.as_ref()],
        bump = program.bump
    )]
    pub program: Account<'info, ProgramState>,
    #[account(
        mut,
        seeds = [MEMBER_SEED, program.key().as_ref(), member.wallet.as_ref()],
        bump = member.bump
    )]
    pub member: Account<'info, Member>,
}

pub fn handle_expire_member(mut ctx: Context<ExpireMember>) -> Result<()> {
    let a = &mut ctx.accounts;
    require_operational(&a.config, &a.org, &a.program)?;
    require!(
        a.program.expiry_mode == EXPIRY_INACTIVITY,
        OqError::ExpiryDisabled
    );
    let window = (a.program.expiry_days as i64)
        .checked_mul(SECONDS_PER_DAY)
        .ok_or(OqError::MathOverflow)?;
    let idle = now()?
        .checked_sub(a.member.last_activity_ts)
        .ok_or(OqError::MathOverflow)?;
    require!(idle > window, OqError::NotExpired);
    require!(a.member.balance > 0, OqError::NothingToExpire);

    let amount = a.member.balance;
    a.program.total_expired = add(a.program.total_expired, amount)?;
    a.member.balance = 0; // synced_total no se toca (regla 7)

    emit!(PointsExpired {
        program: a.program.key(),
        wallet: a.member.wallet,
        amount
    });
    Ok(())
}

// ============================================================ clawback
#[derive(Accounts)]
pub struct Clawback<'info> {
    #[account(seeds = [ORG_SEED, org.org_id.as_ref()], bump = org.bump)]
    pub org: Account<'info, Organization>,
    #[account(
        mut,
        seeds = [PROG_SEED, org.key().as_ref(), program.prog_id.as_ref()],
        bump = program.bump
    )]
    pub program: Account<'info, ProgramState>,
    #[account(address = org.authority @ OqError::Unauthorized)]
    pub authority: Signer<'info>,
    #[account(
        mut,
        seeds = [MEMBER_SEED, program.key().as_ref(), member.wallet.as_ref()],
        bump = member.bump
    )]
    pub member: Account<'info, Member>,
}

pub fn handle_clawback(mut ctx: Context<Clawback>, amount: u64, reason: u8) -> Result<()> {
    let a = &mut ctx.accounts;
    require!(amount > 0, OqError::InvalidParams);
    require!(a.member.balance >= amount, OqError::InsufficientBalance);

    a.member.balance = sub(a.member.balance, amount)?;
    a.program.total_clawed_back = add(a.program.total_clawed_back, amount)?;

    emit!(PointsClawedBack {
        program: a.program.key(),
        wallet: a.member.wallet,
        amount,
        reason
    });
    Ok(())
}
