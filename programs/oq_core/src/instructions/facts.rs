//! Módulo facts: attestations SAS (nivel 3) y lotes merkle + status lists (nivel 1).

use anchor_lang::prelude::*;

use crate::{constants::*, error::OqError, events::*, sas, state::*, utils::*};

// ============================================================ issue_attestation
#[derive(Accounts)]
#[instruction(schema_index: u8)]
pub struct IssueAttestation<'info> {
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(seeds = [ORG_SEED, org.org_id.as_ref()], bump = org.bump)]
    pub org: Account<'info, Organization>,
    #[account(
        seeds = [PROG_SEED, org.key().as_ref(), program.prog_id.as_ref()],
        bump = program.bump
    )]
    pub program: Account<'info, ProgramState>,
    #[account(
        seeds = [SCHEMA_SEED, program.key().as_ref(), &[schema_index]],
        bump = schema.bump
    )]
    pub schema: Account<'info, SchemaConfig>,
    #[account(
        mut,
        seeds = [GRANT_SEED, program.key().as_ref(), issuer.key().as_ref()],
        bump = grant.bump
    )]
    pub grant: Account<'info, IssuerGrant>,
    pub issuer: Signer<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    /// CHECK: PDA firmante de SAS.
    #[account(seeds = [SAS_AUTH_SEED, program.key().as_ref()], bump)]
    pub sas_auth: UncheckedAccount<'info>,
    /// CHECK: credential SAS del programa.
    #[account(address = program.sas_credential @ OqError::InvalidSasAccount)]
    pub sas_credential: UncheckedAccount<'info>,
    /// CHECK: schema SAS del SchemaConfig; owner verificado en el handler.
    #[account(address = schema.sas_schema @ OqError::InvalidSasAccount)]
    pub sas_schema: UncheckedAccount<'info>,
    /// CHECK: attestation a crear; PDA y vacío verificados en el handler.
    #[account(mut)]
    pub attestation: UncheckedAccount<'info>,
    /// CHECK: programa SAS.
    #[account(address = SAS_PROGRAM_ID)]
    pub sas_program: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

pub fn handle_issue_attestation(
    mut ctx: Context<IssueAttestation>,
    schema_index: u8,
    subject: Pubkey,
    event_id: [u8; 16],
    data: Vec<u8>,
) -> Result<()> {
    let a = &mut ctx.accounts;
    require_operational(&a.config, &a.org, &a.program)?;
    require!(
        a.schema.anchor_level == LEVEL_ATTESTATION,
        OqError::WrongAnchorLevel
    );
    require!(data.len() <= MAX_ATTESTATION_DATA as usize, OqError::DataTooLarge);
    let ts = now()?;
    check_grant_for_fact(&mut a.grant, &a.schema, &event_id, 1, ts)?;

    require_keys_eq!(
        *a.sas_schema.owner,
        SAS_PROGRAM_ID,
        OqError::InvalidSasAccount
    );
    let program_key = a.program.key();
    let nonce = attestation_nonce(&program_key, schema_index, &subject, &event_id);
    require_keys_eq!(
        a.attestation.key(),
        sas::attestation_pda(&a.sas_credential.key(), &a.sas_schema.key(), &nonce),
        OqError::InvalidSasAccount
    );
    require!(
        a.attestation.lamports() == 0 && a.attestation.data_is_empty(),
        OqError::DuplicateFact
    );

    let expiry = if a.schema.expiry_secs == 0 {
        0
    } else {
        ts.checked_add(a.schema.expiry_secs)
            .ok_or(OqError::MathOverflow)?
    };
    let seeds: &[&[u8]] = &[SAS_AUTH_SEED, program_key.as_ref(), &[ctx.bumps.sas_auth]];
    sas::create_attestation(
        &a.payer.to_account_info(),
        &a.sas_auth.to_account_info(),
        &a.sas_credential.to_account_info(),
        &a.sas_schema.to_account_info(),
        &a.attestation.to_account_info(),
        &a.system_program.to_account_info(),
        &a.sas_program.to_account_info(),
        &nonce,
        &data,
        expiry,
        seeds,
    )?;

    emit!(AttestationIssued {
        program: program_key,
        schema_index,
        subject,
        event_id,
        attestation: a.attestation.key(),
        issuer: a.issuer.key()
    });
    Ok(())
}

// ============================================================ revoke_attestation
#[derive(Accounts)]
#[instruction(schema_index: u8)]
pub struct RevokeAttestation<'info> {
    #[account(seeds = [ORG_SEED, org.org_id.as_ref()], bump = org.bump)]
    pub org: Account<'info, Organization>,
    #[account(
        seeds = [PROG_SEED, org.key().as_ref(), program.prog_id.as_ref()],
        bump = program.bump
    )]
    pub program: Account<'info, ProgramState>,
    #[account(
        seeds = [SCHEMA_SEED, program.key().as_ref(), &[schema_index]],
        bump = schema.bump
    )]
    pub schema: Account<'info, SchemaConfig>,
    /// Requerido si `signer` no es `org.authority` (D22).
    #[account(
        seeds = [GRANT_SEED, program.key().as_ref(), signer.key().as_ref()],
        bump = grant.bump
    )]
    pub grant: Option<Account<'info, IssuerGrant>>,
    pub signer: Signer<'info>,
    /// Recibe el rent de la attestation cerrada.
    #[account(mut)]
    pub payer: Signer<'info>,
    /// CHECK: PDA firmante de SAS.
    #[account(seeds = [SAS_AUTH_SEED, program.key().as_ref()], bump)]
    pub sas_auth: UncheckedAccount<'info>,
    /// CHECK: credential SAS del programa.
    #[account(address = program.sas_credential @ OqError::InvalidSasAccount)]
    pub sas_credential: UncheckedAccount<'info>,
    /// CHECK: attestation a cerrar; PDA, owner y existencia verificados en el handler.
    #[account(mut)]
    pub attestation: UncheckedAccount<'info>,
    /// CHECK: event authority de SAS.
    #[account(seeds = [SAS_EVENT_AUTHORITY_SEED], bump, seeds::program = SAS_PROGRAM_ID)]
    pub sas_event_authority: UncheckedAccount<'info>,
    /// CHECK: programa SAS.
    #[account(address = SAS_PROGRAM_ID)]
    pub sas_program: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

pub fn handle_revoke_attestation(
    ctx: Context<RevokeAttestation>,
    schema_index: u8,
    subject: Pubkey,
    event_id: [u8; 16],
    reason: u8,
) -> Result<()> {
    let a = &ctx.accounts;
    require!(a.schema.revocable, OqError::NotRevocable);
    let program_key = a.program.key();
    let nonce = attestation_nonce(&program_key, schema_index, &subject, &event_id);
    require_keys_eq!(
        a.attestation.key(),
        sas::attestation_pda(&a.sas_credential.key(), &a.schema.sas_schema, &nonce),
        OqError::InvalidSasAccount
    );
    require!(
        !a.attestation.data_is_empty() && *a.attestation.owner == SAS_PROGRAM_ID,
        OqError::FactNotFound
    );
    check_authority_or_grant(
        &a.signer.key(),
        &a.org,
        a.grant.as_deref(),
        schema_index,
        true,
        now()?,
    )?;

    let seeds: &[&[u8]] = &[SAS_AUTH_SEED, program_key.as_ref(), &[ctx.bumps.sas_auth]];
    sas::close_attestation(
        &a.payer.to_account_info(),
        &a.sas_auth.to_account_info(),
        &a.sas_credential.to_account_info(),
        &a.attestation.to_account_info(),
        &a.sas_event_authority.to_account_info(),
        &a.system_program.to_account_info(),
        &a.sas_program.to_account_info(),
        seeds,
    )?;

    emit!(AttestationRevoked {
        program: program_key,
        schema_index,
        subject,
        event_id,
        attestation: a.attestation.key(),
        reason
    });
    Ok(())
}

// ============================================================ commit_batch
#[derive(Accounts)]
#[instruction(schema_index: u8, event_id: [u8; 16], root: [u8; 32], count: u32, status_list_index: u32)]
pub struct CommitBatch<'info> {
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(seeds = [ORG_SEED, org.org_id.as_ref()], bump = org.bump)]
    pub org: Account<'info, Organization>,
    #[account(
        seeds = [PROG_SEED, org.key().as_ref(), program.prog_id.as_ref()],
        bump = program.bump
    )]
    pub program: Account<'info, ProgramState>,
    #[account(
        mut,
        seeds = [SCHEMA_SEED, program.key().as_ref(), &[schema_index]],
        bump = schema.bump
    )]
    pub schema: Account<'info, SchemaConfig>,
    #[account(
        mut,
        seeds = [GRANT_SEED, program.key().as_ref(), issuer.key().as_ref()],
        bump = grant.bump
    )]
    pub grant: Account<'info, IssuerGrant>,
    pub issuer: Signer<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    /// Debe existir: lo garantizan las seeds (D24).
    #[account(
        seeds = [STATUS_SEED, program.key().as_ref(), &status_list_index.to_le_bytes()],
        bump = status_list.bump
    )]
    pub status_list: Box<Account<'info, StatusList>>,
    #[account(
        init, payer = payer, space = 8 + BatchRoot::INIT_SPACE,
        seeds = [
            BATCH_SEED,
            program.key().as_ref(),
            &[schema_index],
            &schema.next_batch_seq.to_le_bytes()
        ],
        bump
    )]
    pub batch: Account<'info, BatchRoot>,
    pub system_program: Program<'info, System>,
}

pub fn handle_commit_batch(
    mut ctx: Context<CommitBatch>,
    schema_index: u8,
    event_id: [u8; 16],
    root: [u8; 32],
    count: u32,
    status_list_index: u32,
) -> Result<()> {
    let a = &mut ctx.accounts;
    require_operational(&a.config, &a.org, &a.program)?;
    require!(
        a.schema.anchor_level == LEVEL_BATCH,
        OqError::WrongAnchorLevel
    );
    require!(count > 0, OqError::InvalidParams);
    require!(count <= MAX_BATCH, OqError::BatchTooLarge);
    let ts = now()?;
    check_grant_for_fact(&mut a.grant, &a.schema, &event_id, count, ts)?;

    let program_key = a.program.key();
    let seq = a.schema.next_batch_seq;
    let batch = &mut a.batch;
    batch.program = program_key;
    batch.schema_index = schema_index;
    batch.seq = seq;
    batch.root = root;
    batch.count = count;
    batch.issuer = a.issuer.key();
    batch.event_id = event_id;
    batch.created_at = ts;
    batch.status_list_index = status_list_index;
    batch.bump = ctx.bumps.batch;

    a.schema.next_batch_seq = seq.checked_add(1).ok_or(OqError::MathOverflow)?;

    emit!(BatchCommitted {
        program: program_key,
        schema_index,
        seq,
        root,
        count,
        issuer: a.issuer.key(),
        event_id
    });
    Ok(())
}

// ============================================================ create_status_list
#[derive(Accounts)]
#[instruction(list_index: u32)]
pub struct CreateStatusList<'info> {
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
        init, payer = payer, space = 8 + StatusList::INIT_SPACE,
        seeds = [STATUS_SEED, program.key().as_ref(), &list_index.to_le_bytes()], bump
    )]
    pub status_list: Box<Account<'info, StatusList>>,
    pub system_program: Program<'info, System>,
}

pub fn handle_create_status_list(ctx: Context<CreateStatusList>, list_index: u32) -> Result<()> {
    require_not_closed(&ctx.accounts.program)?;
    let program_key = ctx.accounts.program.key();
    let list = &mut ctx.accounts.status_list;
    list.program = program_key;
    list.list_index = list_index;
    list.bits = [0u8; STATUS_LIST_BYTES];
    list.next_free = 0;
    list.bump = ctx.bumps.status_list;
    emit!(StatusListCreated {
        program: program_key,
        list_index
    });
    Ok(())
}

// ============================================================ revoke_batch_entry · reserve_status_bits
#[derive(Accounts)]
#[instruction(schema_index: u8, list_index: u32)]
pub struct StatusListOp<'info> {
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(seeds = [ORG_SEED, org.org_id.as_ref()], bump = org.bump)]
    pub org: Account<'info, Organization>,
    #[account(
        seeds = [PROG_SEED, org.key().as_ref(), program.prog_id.as_ref()],
        bump = program.bump
    )]
    pub program: Account<'info, ProgramState>,
    #[account(
        seeds = [SCHEMA_SEED, program.key().as_ref(), &[schema_index]],
        bump = schema.bump
    )]
    pub schema: Account<'info, SchemaConfig>,
    #[account(
        mut,
        seeds = [STATUS_SEED, program.key().as_ref(), &list_index.to_le_bytes()],
        bump = status_list.bump
    )]
    pub status_list: Box<Account<'info, StatusList>>,
    /// Requerido si `signer` no es `org.authority`.
    #[account(
        seeds = [GRANT_SEED, program.key().as_ref(), signer.key().as_ref()],
        bump = grant.bump
    )]
    pub grant: Option<Account<'info, IssuerGrant>>,
    pub signer: Signer<'info>,
}

pub fn handle_revoke_batch_entry(
    mut ctx: Context<StatusListOp>,
    schema_index: u8,
    list_index: u32,
    bit: u16,
    reason: u8,
) -> Result<()> {
    let a = &mut ctx.accounts;
    require!(
        a.schema.anchor_level == LEVEL_BATCH,
        OqError::WrongAnchorLevel
    );
    require!(a.schema.revocable, OqError::NotRevocable);
    require!(bit < a.status_list.next_free, OqError::BitOutOfRange);
    check_authority_or_grant(
        &a.signer.key(),
        &a.org,
        a.grant.as_deref(),
        schema_index,
        true,
        now()?,
    )?;

    a.status_list.set(bit); // idempotente
    emit!(BatchEntryRevoked {
        program: a.program.key(),
        schema_index,
        list_index,
        bit,
        reason
    });
    Ok(())
}

pub fn handle_reserve_status_bits(
    mut ctx: Context<StatusListOp>,
    schema_index: u8,
    list_index: u32,
    n: u16,
) -> Result<()> {
    let a = &mut ctx.accounts;
    require_operational(&a.config, &a.org, &a.program)?;
    require!(
        a.schema.anchor_level == LEVEL_BATCH,
        OqError::WrongAnchorLevel
    );
    require!(n > 0, OqError::InvalidParams);
    require!(n as u32 <= MAX_BATCH, OqError::BatchTooLarge);
    check_authority_or_grant(
        &a.signer.key(),
        &a.org,
        a.grant.as_deref(),
        schema_index,
        false,
        now()?,
    )?;
    let from = a.status_list.next_free;
    let next = from as u32 + n as u32;
    require!(next <= STATUS_LIST_BITS, OqError::StatusListFull);
    a.status_list.next_free = next as u16;

    emit!(StatusBitsReserved {
        program: a.program.key(),
        list_index,
        from,
        n
    });
    Ok(())
}
