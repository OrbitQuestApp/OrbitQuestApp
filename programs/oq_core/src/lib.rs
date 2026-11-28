//! OrbitQuest `oq_core`: hechos verificables (SAS nivel 3 + lotes merkle nivel 1)
//! y puntos (saldo en PDA `Member`). Especificación en `orbitquest-spec/docs/`.

pub mod constants;
pub mod error;
pub mod events;
pub mod instructions;
pub mod sas;
pub mod state;
pub mod utils;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("5AfmEZvPxQ2cexY7mx71haivJbZvLtHHNEmp9qNn58Me");

#[program]
pub mod oq_core {
    use super::*;

    // ---------------------------------------------------------------- registry
    pub fn init_config(ctx: Context<InitConfig>, admin: Pubkey) -> Result<()> {
        registry::handle_init_config(ctx, admin)
    }

    pub fn set_paused(ctx: Context<AdminConfig>, paused: bool) -> Result<()> {
        registry::handle_set_paused(ctx, paused)
    }

    pub fn set_admin(ctx: Context<AdminConfig>, new_admin: Pubkey) -> Result<()> {
        registry::handle_set_admin(ctx, new_admin)
    }

    pub fn create_org(ctx: Context<CreateOrg>, org_id: [u8; 16], authority: Pubkey) -> Result<()> {
        registry::handle_create_org(ctx, org_id, authority)
    }

    pub fn set_org_status(ctx: Context<SetOrgStatus>, status: u8) -> Result<()> {
        registry::handle_set_org_status(ctx, status)
    }

    pub fn set_org_authority(ctx: Context<SetOrgAuthority>, new: Pubkey) -> Result<()> {
        registry::handle_set_org_authority(ctx, new)
    }

    pub fn create_program(
        ctx: Context<CreateProgram>,
        prog_id: [u8; 16],
        params: ProgramParams,
    ) -> Result<()> {
        registry::handle_create_program(ctx, prog_id, params)
    }

    pub fn update_program(ctx: Context<ProgramAdmin>, params: UpdateProgramParams) -> Result<()> {
        registry::handle_update_program(ctx, params)
    }

    pub fn set_program_status(ctx: Context<ProgramAdmin>, status: u8) -> Result<()> {
        registry::handle_set_program_status(ctx, status)
    }

    pub fn add_schema(
        ctx: Context<AddSchema>,
        index: u8,
        anchor_level: u8,
        expiry_secs: i64,
        revocable: bool,
        sas_schema_args: Option<SasSchemaArgs>,
    ) -> Result<()> {
        registry::handle_add_schema(ctx, index, anchor_level, expiry_secs, revocable, sas_schema_args)
    }

    pub fn set_schema_paused(ctx: Context<SetSchemaPaused>, index: u8, paused: bool) -> Result<()> {
        registry::handle_set_schema_paused(ctx, index, paused)
    }

    pub fn create_grant(ctx: Context<CreateGrant>, signer: Pubkey, params: GrantParams) -> Result<()> {
        registry::handle_create_grant(ctx, signer, params)
    }

    pub fn update_grant(
        ctx: Context<GrantAdmin>,
        facts_cap_per_period: u32,
        max_points_per_sync: u64,
        points_cap_per_period: u64,
        period_secs: u32,
    ) -> Result<()> {
        registry::handle_update_grant(
            ctx,
            facts_cap_per_period,
            max_points_per_sync,
            points_cap_per_period,
            period_secs,
        )
    }

    pub fn revoke_grant(ctx: Context<GrantAdmin>) -> Result<()> {
        registry::handle_revoke_grant(ctx)
    }

    // ---------------------------------------------------------------- facts
    pub fn issue_attestation(
        ctx: Context<IssueAttestation>,
        schema_index: u8,
        subject: Pubkey,
        event_id: [u8; 16],
        data: Vec<u8>,
    ) -> Result<()> {
        facts::handle_issue_attestation(ctx, schema_index, subject, event_id, data)
    }

    pub fn revoke_attestation(
        ctx: Context<RevokeAttestation>,
        schema_index: u8,
        subject: Pubkey,
        event_id: [u8; 16],
        reason: u8,
    ) -> Result<()> {
        facts::handle_revoke_attestation(ctx, schema_index, subject, event_id, reason)
    }

    pub fn commit_batch(
        ctx: Context<CommitBatch>,
        schema_index: u8,
        event_id: [u8; 16],
        root: [u8; 32],
        count: u32,
        status_list_index: u32,
    ) -> Result<()> {
        facts::handle_commit_batch(ctx, schema_index, event_id, root, count, status_list_index)
    }

    pub fn create_status_list(ctx: Context<CreateStatusList>, list_index: u32) -> Result<()> {
        facts::handle_create_status_list(ctx, list_index)
    }

    pub fn revoke_batch_entry(
        ctx: Context<StatusListOp>,
        schema_index: u8,
        list_index: u32,
        bit: u16,
        reason: u8,
    ) -> Result<()> {
        facts::handle_revoke_batch_entry(ctx, schema_index, list_index, bit, reason)
    }

    pub fn reserve_status_bits(
        ctx: Context<StatusListOp>,
        schema_index: u8,
        list_index: u32,
        n: u16,
    ) -> Result<()> {
        facts::handle_reserve_status_bits(ctx, schema_index, list_index, n)
    }

    // ---------------------------------------------------------------- points
    pub fn sync_points(ctx: Context<SyncPoints>, wallet: Pubkey, new_total: u64) -> Result<()> {
        points::handle_sync_points(ctx, wallet, new_total)
    }

    pub fn redeem(ctx: Context<Redeem>, amount: u64, redemption_id: [u8; 16]) -> Result<()> {
        points::handle_redeem(ctx, amount, redemption_id)
    }

    pub fn expire_member(ctx: Context<ExpireMember>) -> Result<()> {
        points::handle_expire_member(ctx)
    }

    pub fn clawback(ctx: Context<Clawback>, amount: u64, reason: u8) -> Result<()> {
        points::handle_clawback(ctx, amount, reason)
    }
}
