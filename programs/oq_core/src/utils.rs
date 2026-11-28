//! Validaciones compartidas. Cada `require!` sigue el orden de 03-instrucciones (D24).

use anchor_lang::prelude::*;

use crate::{constants::*, error::OqError, state::*};

pub fn now() -> Result<i64> {
    Ok(Clock::get()?.unix_timestamp)
}

/// Pausa global, org y programa (D20, D21). Solo para emisión, sync, canje y vencimiento.
pub fn require_operational(
    config: &Config,
    org: &Organization,
    program: &ProgramState,
) -> Result<()> {
    require!(!config.paused, OqError::ProgramPaused);
    require!(org.status == ORG_ACTIVE, OqError::OrgInactive);
    require!(program.status == PROGRAM_ACTIVE, OqError::ProgramInactive);
    Ok(())
}

/// Instrucciones de configuración en un programa cerrado (D26).
pub fn require_not_closed(program: &ProgramState) -> Result<()> {
    require!(program.status != PROGRAM_CLOSED, OqError::ProgramInactive);
    Ok(())
}

pub fn schema_in_mask(mask: u64, index: u8) -> bool {
    index < MAX_SCHEMAS && (mask >> index) & 1 == 1
}

/// Pasos 1 y 2 de la validación de grant.
pub fn check_grant_active(grant: &IssuerGrant, now: i64) -> Result<()> {
    require!(grant.revoked_at == 0, OqError::GrantRevoked);
    require!(
        grant.valid_from <= now && now <= grant.valid_until,
        OqError::GrantNotActive
    );
    Ok(())
}

/// Paso 6: reinicio de periodo.
pub fn roll_period(grant: &mut IssuerGrant, now: i64) -> Result<()> {
    let end = grant
        .period_start
        .checked_add(grant.period_secs as i64)
        .ok_or(OqError::MathOverflow)?;
    if now >= end {
        grant.period_start = now;
        grant.facts_used_in_period = 0;
        grant.points_used_in_period = 0;
    }
    Ok(())
}

/// `check_grant_for_fact(grant, schema, event_id, n)` — pasos 1 a 8.
pub fn check_grant_for_fact(
    grant: &mut IssuerGrant,
    schema: &SchemaConfig,
    event_id: &[u8; 16],
    n: u32,
    now: i64,
) -> Result<()> {
    check_grant_active(grant, now)?;
    require!(
        schema_in_mask(grant.schemas_bitmask, schema.index),
        OqError::SchemaNotAllowed
    );
    require!(!schema.paused, OqError::SchemaPaused);
    require!(
        grant.event_id == NO_EVENT || grant.event_id == *event_id,
        OqError::EventMismatch
    );
    roll_period(grant, now)?;
    let used = grant
        .facts_used_in_period
        .checked_add(n)
        .ok_or(OqError::MathOverflow)?;
    require!(used <= grant.facts_cap_per_period, OqError::FactsCapExceeded);
    grant.facts_used_in_period = used;
    Ok(())
}

/// Firma `org.authority` o el signer de un grant (D22, D27).
/// Con grant: vigente, `can_revoke` (si se pide) y el schema en su bitmask.
pub fn check_authority_or_grant(
    signer: &Pubkey,
    org: &Organization,
    grant: Option<&IssuerGrant>,
    schema_index: u8,
    require_can_revoke: bool,
    now: i64,
) -> Result<()> {
    if *signer == org.authority {
        return Ok(());
    }
    let grant = grant.ok_or(OqError::Unauthorized)?;
    require_keys_eq!(grant.signer, *signer, OqError::Unauthorized);
    check_grant_active(grant, now)?;
    if require_can_revoke {
        require!(grant.can_revoke, OqError::Unauthorized);
    }
    require!(
        schema_in_mask(grant.schemas_bitmask, schema_index),
        OqError::SchemaNotAllowed
    );
    Ok(())
}

/// Validaciones comunes a `create_program` / `update_program`, en orden.
pub fn validate_program_params(
    kind: u8,
    min_identity_level: u8,
    expiry_mode: u8,
    expiry_days: u16,
    funding: u8,
) -> Result<()> {
    require!(
        expiry_mode == EXPIRY_NONE || expiry_mode == EXPIRY_INACTIVITY,
        OqError::InvalidParams
    );
    require!(
        expiry_mode != EXPIRY_INACTIVITY || expiry_days > 0,
        OqError::InvalidParams
    );
    require!(min_identity_level <= MAX_IDENTITY_LEVEL, OqError::InvalidParams);
    require!(
        funding == FUNDING_PREPAID || funding == FUNDING_SPONSORED,
        OqError::InvalidParams
    );
    require!(kind <= KIND_MAX, OqError::InvalidParams);
    Ok(())
}

/// `nonce = sha256("oq:att:v1" || program || schema_index || subject || event_id)` (04-formatos).
pub fn attestation_nonce(
    program: &Pubkey,
    schema_index: u8,
    subject: &Pubkey,
    event_id: &[u8; 16],
) -> Pubkey {
    let h = solana_sha256_hasher::hashv(&[
        NONCE_DOMAIN,
        program.as_ref(),
        &[schema_index],
        subject.as_ref(),
        event_id,
    ]);
    Pubkey::new_from_array(h.to_bytes())
}

pub fn add(a: u64, b: u64) -> Result<u64> {
    a.checked_add(b).ok_or_else(|| error!(OqError::MathOverflow))
}

pub fn sub(a: u64, b: u64) -> Result<u64> {
    a.checked_sub(b).ok_or_else(|| error!(OqError::MathOverflow))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sas;

    /// Vector compartido con `clients/js/src/oq.ts`: ambos lados deben coincidir.
    #[test]
    fn nonce_and_sas_pdas_match_ts_client() {
        let program = pubkey!("11111111111111111111111111111112");
        let subject = pubkey!("SysvarC1ock11111111111111111111111111111111");
        let event = [4u8; 16];
        let nonce = attestation_nonce(&program, 1, &subject, &event);
        assert_eq!(nonce, pubkey!("C2ajEsu3HmRLrPLvZ9D58dEETnw1uUitY2jCstWqn8Zk"));

        let sas_auth = Pubkey::find_program_address(&[SAS_AUTH_SEED, program.as_ref()], &crate::ID).0;
        let cred = sas::credential_pda(&sas_auth);
        assert_eq!(cred, pubkey!("54Pa2UMHx9pDangFCyZiLRnhpt5cECSsbpQsPQLZXFmD"));
        let att = sas::attestation_pda(&cred, &sas::schema_pda(&cred, 1), &nonce);
        assert_eq!(att, pubkey!("BL2vNYKLbBKUpEBaiTioDZdvEU2fAxzXVP7uRCuPtam"));
    }
}
