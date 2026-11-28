//! Módulo registry: Config, Organization, Program, SchemaConfig, IssuerGrant.

use anchor_lang::prelude::*;

use crate::{constants::*, error::OqError, events::*, sas, state::*, utils::*};

// ============================================================ init_config
#[derive(Accounts)]
pub struct InitConfig<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(init, payer = payer, space = 8 + Config::INIT_SPACE, seeds = [CONFIG_SEED], bump)]
    pub config: Account<'info, Config>,
    #[account(address = crate::ID)]
    pub this_program: Program<'info, crate::program::OqCore>,
    /// Solo el upgrade authority (deployer) puede inicializar.
    #[account(
        constraint = this_program.programdata_address()? == Some(program_data.key()) @ OqError::Unauthorized,
        constraint = program_data.upgrade_authority_address == Some(payer.key()) @ OqError::Unauthorized,
    )]
    pub program_data: Account<'info, ProgramData>,
    pub system_program: Program<'info, System>,
}

pub fn handle_init_config(ctx: Context<InitConfig>, admin: Pubkey) -> Result<()> {
    let config = &mut ctx.accounts.config;
    config.admin = admin;
    config.paused = false;
    config.bump = ctx.bumps.config;
    emit!(ConfigInitialized { admin });
    Ok(())
}

// ============================================================ set_paused · set_admin
#[derive(Accounts)]
pub struct AdminConfig<'info> {
    #[account(mut, seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(address = config.admin @ OqError::Unauthorized)]
    pub admin: Signer<'info>,
}

pub fn handle_set_paused(ctx: Context<AdminConfig>, paused: bool) -> Result<()> {
    ctx.accounts.config.paused = paused;
    emit!(PausedSet { paused });
    Ok(())
}

pub fn handle_set_admin(ctx: Context<AdminConfig>, new_admin: Pubkey) -> Result<()> {
    let old = ctx.accounts.config.admin;
    ctx.accounts.config.admin = new_admin;
    emit!(AdminChanged { old, new: new_admin });
    Ok(())
}

// ============================================================ create_org
#[derive(Accounts)]
#[instruction(org_id: [u8; 16])]
pub struct CreateOrg<'info> {
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(address = config.admin @ OqError::Unauthorized)]
    pub admin: Signer<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        init, payer = payer, space = 8 + Organization::INIT_SPACE,
        seeds = [ORG_SEED, org_id.as_ref()], bump
    )]
    pub org: Account<'info, Organization>,
    pub system_program: Program<'info, System>,
}

pub fn handle_create_org(ctx: Context<CreateOrg>, org_id: [u8; 16], authority: Pubkey) -> Result<()> {
    let org = &mut ctx.accounts.org;
    org.org_id = org_id;
    org.authority = authority;
    org.status = ORG_ACTIVE;
    org.created_at = now()?;
    org.bump = ctx.bumps.org;
    emit!(OrgCreated {
        org: org.key(),
        org_id,
        authority
    });
    Ok(())
}

// ============================================================ set_org_status · set_org_authority
#[derive(Accounts)]
pub struct SetOrgStatus<'info> {
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(address = config.admin @ OqError::Unauthorized)]
    pub admin: Signer<'info>,
    #[account(mut, seeds = [ORG_SEED, org.org_id.as_ref()], bump = org.bump)]
    pub org: Account<'info, Organization>,
}

pub fn handle_set_org_status(ctx: Context<SetOrgStatus>, status: u8) -> Result<()> {
    require!(
        status == ORG_ACTIVE || status == ORG_SUSPENDED,
        OqError::InvalidParams
    );
    let org = &mut ctx.accounts.org;
    org.status = status;
    emit!(OrgStatusChanged {
        org: org.key(),
        status
    });
    Ok(())
}

#[derive(Accounts)]
pub struct SetOrgAuthority<'info> {
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(mut, seeds = [ORG_SEED, org.org_id.as_ref()], bump = org.bump)]
    pub org: Account<'info, Organization>,
    /// `org.authority` o `config.admin` (se valida en el handler).
    pub signer: Signer<'info>,
}

pub fn handle_set_org_authority(ctx: Context<SetOrgAuthority>, new: Pubkey) -> Result<()> {
    let signer = ctx.accounts.signer.key();
    require!(
        signer == ctx.accounts.org.authority || signer == ctx.accounts.config.admin,
        OqError::Unauthorized
    );
    let org = &mut ctx.accounts.org;
    let old = org.authority;
    org.authority = new;
    emit!(OrgAuthorityChanged {
        org: org.key(),
        old,
        new
    });
    Ok(())
}

// ============================================================ create_program
#[derive(Accounts)]
#[instruction(prog_id: [u8; 16])]
pub struct CreateProgram<'info> {
    #[account(seeds = [ORG_SEED, org.org_id.as_ref()], bump = org.bump)]
    pub org: Account<'info, Organization>,
    #[account(address = org.authority @ OqError::Unauthorized)]
    pub authority: Signer<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        init, payer = payer, space = 8 + ProgramState::INIT_SPACE,
        seeds = [PROG_SEED, org.key().as_ref(), prog_id.as_ref()], bump
    )]
    pub program: Account<'info, ProgramState>,
    /// CHECK: PDA sin datos; authority y único signer del credential SAS.
    #[account(seeds = [SAS_AUTH_SEED, program.key().as_ref()], bump)]
    pub sas_auth: UncheckedAccount<'info>,
    /// CHECK: credential SAS a crear por CPI; dirección fijada por D23.
    #[account(
        mut,
        seeds = [SAS_CREDENTIAL_SEED, sas_auth.key().as_ref(), SAS_CREDENTIAL_NAME.as_bytes()],
        bump,
        seeds::program = SAS_PROGRAM_ID
    )]
    pub sas_credential: UncheckedAccount<'info>,
    /// CHECK: programa SAS.
    #[account(address = SAS_PROGRAM_ID)]
    pub sas_program: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

pub fn handle_create_program(
    ctx: Context<CreateProgram>,
    prog_id: [u8; 16],
    params: ProgramParams,
) -> Result<()> {
    validate_program_params(
        params.kind,
        params.min_identity_level,
        params.expiry_mode,
        params.expiry_days,
        params.funding,
    )?;

    let a = &ctx.accounts;
    let program_key = a.program.key();
    let seeds: &[&[u8]] = &[SAS_AUTH_SEED, program_key.as_ref(), &[ctx.bumps.sas_auth]];
    sas::create_credential(
        &a.payer.to_account_info(),
        &a.sas_credential.to_account_info(),
        &a.sas_auth.to_account_info(),
        &a.system_program.to_account_info(),
        &a.sas_program.to_account_info(),
        seeds,
    )?;

    let org_key = a.org.key();
    let sas_credential = a.sas_credential.key();
    let program = &mut ctx.accounts.program;
    program.org = org_key;
    program.prog_id = prog_id;
    program.kind = params.kind;
    program.sas_credential = sas_credential;
    program.min_identity_level = params.min_identity_level;
    program.points_enabled = params.points_enabled;
    program.expiry_mode = params.expiry_mode;
    program.expiry_days = params.expiry_days;
    program.total_released = 0;
    program.total_redeemed = 0;
    program.total_expired = 0;
    program.total_clawed_back = 0;
    program.schema_count = 0;
    program.funding = params.funding;
    program.status = PROGRAM_ACTIVE;
    program.bump = ctx.bumps.program;

    emit!(ProgramCreated {
        org: org_key,
        program: program_key,
        prog_id,
        sas_credential
    });
    Ok(())
}

// ============================================================ update_program · set_program_status
#[derive(Accounts)]
pub struct ProgramAdmin<'info> {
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
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, PartialEq)]
pub struct UpdateProgramParams {
    pub min_identity_level: u8,
    pub points_enabled: bool,
    pub expiry_mode: u8,
    pub expiry_days: u16,
    pub funding: u8,
}

pub fn handle_update_program(ctx: Context<ProgramAdmin>, params: UpdateProgramParams) -> Result<()> {
    let program = &mut ctx.accounts.program;
    require_not_closed(program)?;
    validate_program_params(
        program.kind,
        params.min_identity_level,
        params.expiry_mode,
        params.expiry_days,
        params.funding,
    )?;
    program.min_identity_level = params.min_identity_level;
    program.points_enabled = params.points_enabled;
    program.expiry_mode = params.expiry_mode;
    program.expiry_days = params.expiry_days;
    program.funding = params.funding;
    emit!(ProgramUpdated {
        program: program.key()
    });
    Ok(())
}

pub fn handle_set_program_status(ctx: Context<ProgramAdmin>, status: u8) -> Result<()> {
    let program = &mut ctx.accounts.program;
    require_not_closed(program)?;
    require!(status <= PROGRAM_CLOSED, OqError::InvalidParams);
    program.status = status;
    emit!(ProgramStatusChanged {
        program: program.key(),
        status
    });
    Ok(())
}

// ============================================================ add_schema
#[derive(Accounts)]
#[instruction(index: u8)]
pub struct AddSchema<'info> {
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
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        init, payer = payer, space = 8 + SchemaConfig::INIT_SPACE,
        seeds = [SCHEMA_SEED, program.key().as_ref(), &[index]], bump
    )]
    pub schema: Account<'info, SchemaConfig>,
    /// CHECK: PDA firmante de SAS.
    #[account(seeds = [SAS_AUTH_SEED, program.key().as_ref()], bump)]
    pub sas_auth: UncheckedAccount<'info>,
    /// CHECK: credential SAS del programa.
    #[account(address = program.sas_credential @ OqError::InvalidSasAccount)]
    pub sas_credential: UncheckedAccount<'info>,
    /// CHECK: schema SAS a crear (solo nivel 3); dirección verificada en el handler (D23).
    #[account(mut)]
    pub sas_schema: Option<UncheckedAccount<'info>>,
    /// CHECK: programa SAS.
    #[account(address = SAS_PROGRAM_ID)]
    pub sas_program: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

pub fn handle_add_schema(
    ctx: Context<AddSchema>,
    index: u8,
    anchor_level: u8,
    expiry_secs: i64,
    revocable: bool,
    sas_schema_args: Option<SasSchemaArgs>,
) -> Result<()> {
    let a = &ctx.accounts;
    require_not_closed(&a.program)?;
    require!(index < MAX_SCHEMAS, OqError::SchemaIndexOutOfRange);
    require!(
        index == a.program.schema_count,
        OqError::SchemaIndexOutOfRange
    );
    require!(
        anchor_level == LEVEL_BATCH || anchor_level == LEVEL_ATTESTATION,
        OqError::WrongAnchorLevel
    );
    require!(expiry_secs >= 0, OqError::InvalidParams);

    let mut sas_schema_key = Pubkey::default();
    if anchor_level == LEVEL_ATTESTATION {
        let args = sas_schema_args.as_ref().ok_or(OqError::InvalidParams)?;
        let sas_schema = a.sas_schema.as_ref().ok_or(OqError::InvalidParams)?;
        require_keys_eq!(
            sas_schema.key(),
            sas::schema_pda(&a.program.sas_credential, index),
            OqError::InvalidSasAccount
        );
        let program_key = a.program.key();
        let seeds: &[&[u8]] = &[SAS_AUTH_SEED, program_key.as_ref(), &[ctx.bumps.sas_auth]];
        sas::create_schema(
            &a.payer.to_account_info(),
            &a.sas_auth.to_account_info(),
            &a.sas_credential.to_account_info(),
            &sas_schema.to_account_info(),
            &a.system_program.to_account_info(),
            &a.sas_program.to_account_info(),
            index,
            args,
            seeds,
        )?;
        sas_schema_key = sas_schema.key();
    }

    let program_key = ctx.accounts.program.key();
    let schema = &mut ctx.accounts.schema;
    schema.program = program_key;
    schema.index = index;
    schema.sas_schema = sas_schema_key;
    schema.anchor_level = anchor_level;
    schema.expiry_secs = expiry_secs;
    schema.revocable = revocable;
    schema.paused = false;
    schema.next_batch_seq = 0;
    schema.bump = ctx.bumps.schema;

    let program = &mut ctx.accounts.program;
    program.schema_count = program
        .schema_count
        .checked_add(1)
        .ok_or(OqError::MathOverflow)?;

    emit!(SchemaAdded {
        program: program_key,
        index,
        anchor_level,
        sas_schema: sas_schema_key
    });
    Ok(())
}

// ============================================================ set_schema_paused
#[derive(Accounts)]
#[instruction(index: u8)]
pub struct SetSchemaPaused<'info> {
    #[account(seeds = [ORG_SEED, org.org_id.as_ref()], bump = org.bump)]
    pub org: Account<'info, Organization>,
    #[account(
        seeds = [PROG_SEED, org.key().as_ref(), program.prog_id.as_ref()],
        bump = program.bump
    )]
    pub program: Account<'info, ProgramState>,
    #[account(address = org.authority @ OqError::Unauthorized)]
    pub authority: Signer<'info>,
    #[account(
        mut,
        seeds = [SCHEMA_SEED, program.key().as_ref(), &[index]],
        bump = schema.bump
    )]
    pub schema: Account<'info, SchemaConfig>,
}

pub fn handle_set_schema_paused(ctx: Context<SetSchemaPaused>, index: u8, paused: bool) -> Result<()> {
    require_not_closed(&ctx.accounts.program)?;
    ctx.accounts.schema.paused = paused;
    emit!(SchemaPaused {
        program: ctx.accounts.program.key(),
        index,
        paused
    });
    Ok(())
}

// ============================================================ create_grant
#[derive(Accounts)]
#[instruction(signer: Pubkey)]
pub struct CreateGrant<'info> {
    #[account(seeds = [ORG_SEED, org.org_id.as_ref()], bump = org.bump)]
    pub org: Account<'info, Organization>,
    #[account(
        seeds = [PROG_SEED, org.key().as_ref(), program.prog_id.as_ref()],
        bump = program.bump
    )]
    pub program: Account<'info, ProgramState>,
    #[account(address = org.authority @ OqError::Unauthorized)]
    pub authority: Signer<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        init, payer = payer, space = 8 + IssuerGrant::INIT_SPACE,
        seeds = [GRANT_SEED, program.key().as_ref(), signer.as_ref()], bump
    )]
    pub grant: Account<'info, IssuerGrant>,
    pub system_program: Program<'info, System>,
}

pub fn handle_create_grant(ctx: Context<CreateGrant>, signer: Pubkey, params: GrantParams) -> Result<()> {
    let program = &ctx.accounts.program;
    require_not_closed(program)?;
    require!(
        params.valid_from < params.valid_until,
        OqError::InvalidParams
    );
    require!(params.period_secs > 0, OqError::InvalidParams);
    let schema_count = program.schema_count as u32;
    let bits_ok = schema_count >= 64 || params.schemas_bitmask >> schema_count == 0;
    require!(bits_ok, OqError::InvalidParams);

    let program_key = program.key();
    let grant_key = ctx.accounts.grant.key();
    let grant = &mut ctx.accounts.grant;
    grant.program = program_key;
    grant.signer = signer;
    grant.schemas_bitmask = params.schemas_bitmask;
    grant.facts_cap_per_period = params.facts_cap_per_period;
    grant.facts_used_in_period = 0;
    grant.points_allowed = params.points_allowed;
    grant.max_points_per_sync = params.max_points_per_sync;
    grant.points_cap_per_period = params.points_cap_per_period;
    grant.points_used_in_period = 0;
    grant.period_secs = params.period_secs;
    grant.period_start = now()?;
    grant.valid_from = params.valid_from;
    grant.valid_until = params.valid_until;
    grant.event_id = params.event_id;
    grant.can_revoke = params.can_revoke;
    grant.revoked_at = 0;
    grant.bump = ctx.bumps.grant;

    emit!(GrantCreated {
        program: program_key,
        grant: grant_key,
        signer
    });
    Ok(())
}

// ============================================================ update_grant · revoke_grant
#[derive(Accounts)]
pub struct GrantAdmin<'info> {
    #[account(seeds = [ORG_SEED, org.org_id.as_ref()], bump = org.bump)]
    pub org: Account<'info, Organization>,
    #[account(
        seeds = [PROG_SEED, org.key().as_ref(), program.prog_id.as_ref()],
        bump = program.bump
    )]
    pub program: Account<'info, ProgramState>,
    #[account(address = org.authority @ OqError::Unauthorized)]
    pub authority: Signer<'info>,
    #[account(
        mut,
        seeds = [GRANT_SEED, program.key().as_ref(), grant.signer.as_ref()],
        bump = grant.bump
    )]
    pub grant: Account<'info, IssuerGrant>,
}

pub fn handle_update_grant(
    ctx: Context<GrantAdmin>,
    facts_cap_per_period: u32,
    max_points_per_sync: u64,
    points_cap_per_period: u64,
    period_secs: u32,
) -> Result<()> {
    require_not_closed(&ctx.accounts.program)?;
    let grant = &mut ctx.accounts.grant;
    require!(grant.revoked_at == 0, OqError::GrantRevoked);
    require!(period_secs > 0, OqError::InvalidParams);
    // D18: no toca period_start ni los contadores.
    grant.facts_cap_per_period = facts_cap_per_period;
    grant.max_points_per_sync = max_points_per_sync;
    grant.points_cap_per_period = points_cap_per_period;
    grant.period_secs = period_secs;
    emit!(GrantUpdated {
        program: ctx.accounts.program.key(),
        grant: grant.key()
    });
    Ok(())
}

pub fn handle_revoke_grant(ctx: Context<GrantAdmin>) -> Result<()> {
    let grant = &mut ctx.accounts.grant;
    require!(grant.revoked_at == 0, OqError::GrantRevoked);
    let ts = now()?;
    grant.revoked_at = ts;
    emit!(GrantRevoked {
        program: ctx.accounts.program.key(),
        grant: grant.key(),
        revoked_at: ts
    });
    Ok(())
}
