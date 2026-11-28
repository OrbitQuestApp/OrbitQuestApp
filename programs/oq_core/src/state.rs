use anchor_lang::prelude::*;

use crate::constants::STATUS_LIST_BYTES;

/// Global. Seeds `["config"]` · 42 bytes.
#[account]
#[derive(InitSpace)]
pub struct Config {
    pub admin: Pubkey,
    pub paused: bool,
    pub bump: u8,
}

/// Seeds `["org", org_id]` · 66 bytes.
#[account]
#[derive(InitSpace)]
pub struct Organization {
    pub org_id: [u8; 16],
    pub authority: Pubkey,
    pub status: u8,
    pub created_at: i64,
    pub bump: u8,
}

/// La cuenta `Program` de la spec. Se llama `ProgramState` para no chocar con
/// `anchor_lang::prelude::Program`. Seeds `["prog", org, prog_id]` · 130 bytes.
#[account]
#[derive(InitSpace)]
pub struct ProgramState {
    pub org: Pubkey,
    pub prog_id: [u8; 16],
    pub kind: u8,
    pub sas_credential: Pubkey,
    pub min_identity_level: u8,
    pub points_enabled: bool,
    pub expiry_mode: u8,
    pub expiry_days: u16,
    pub total_released: u64,
    pub total_redeemed: u64,
    pub total_expired: u64,
    pub total_clawed_back: u64,
    pub schema_count: u8,
    pub funding: u8,
    pub status: u8,
    pub bump: u8,
}

/// Seeds `["schema", program, index]` · 93 bytes.
#[account]
#[derive(InitSpace)]
pub struct SchemaConfig {
    pub program: Pubkey,
    pub index: u8,
    pub sas_schema: Pubkey,
    pub anchor_level: u8,
    pub expiry_secs: i64,
    pub revocable: bool,
    pub paused: bool,
    pub next_batch_seq: u64,
    pub bump: u8,
}

/// Seeds `["grant", program, signer]` · 167 bytes. Nunca se cierra (D18).
#[account]
#[derive(InitSpace)]
pub struct IssuerGrant {
    pub program: Pubkey,
    pub signer: Pubkey,
    pub schemas_bitmask: u64,
    pub facts_cap_per_period: u32,
    pub facts_used_in_period: u32,
    pub points_allowed: bool,
    pub max_points_per_sync: u64,
    pub points_cap_per_period: u64,
    pub points_used_in_period: u64,
    pub period_secs: u32,
    pub period_start: i64,
    pub valid_from: i64,
    pub valid_until: i64,
    pub event_id: [u8; 16],
    pub can_revoke: bool,
    pub revoked_at: i64,
    pub bump: u8,
}

/// Seeds `["batch", program, schema_index, seq]` · 146 bytes.
#[account]
#[derive(InitSpace)]
pub struct BatchRoot {
    pub program: Pubkey,
    pub schema_index: u8,
    pub seq: u64,
    pub root: [u8; 32],
    pub count: u32,
    pub issuer: Pubkey,
    pub event_id: [u8; 16],
    pub created_at: i64,
    pub status_list_index: u32,
    pub bump: u8,
}

/// Seeds `["status", program, list_index]` · 1_071 bytes (8_192 entradas).
#[account]
#[derive(InitSpace)]
pub struct StatusList {
    pub program: Pubkey,
    pub list_index: u32,
    pub bits: [u8; STATUS_LIST_BYTES],
    pub next_free: u16,
    pub bump: u8,
}

impl StatusList {
    pub fn is_set(&self, bit: u16) -> bool {
        self.bits[(bit / 8) as usize] & (1u8 << (bit % 8)) != 0
    }
    pub fn set(&mut self, bit: u16) {
        self.bits[(bit / 8) as usize] |= 1u8 << (bit % 8);
    }
}

/// Seeds `["member", program, wallet]` · 105 bytes.
#[account]
#[derive(InitSpace)]
pub struct Member {
    pub program: Pubkey,
    pub wallet: Pubkey,
    pub synced_total: u64,
    pub balance: u64,
    pub total_redeemed: u64,
    pub last_activity_ts: i64,
    pub bump: u8,
}

/// Argumentos para el schema SAS de un `SchemaConfig` de nivel 3.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, PartialEq)]
pub struct SasSchemaArgs {
    pub description: String,
    pub layout: Vec<u8>,
    pub field_names: Vec<String>,
}

/// Parámetros de `create_program` / `update_program`.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, PartialEq)]
pub struct ProgramParams {
    pub kind: u8,
    pub min_identity_level: u8,
    pub points_enabled: bool,
    pub expiry_mode: u8,
    pub expiry_days: u16,
    pub funding: u8,
}

/// Parámetros de `create_grant`.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, PartialEq)]
pub struct GrantParams {
    pub schemas_bitmask: u64,
    pub facts_cap_per_period: u32,
    pub points_allowed: bool,
    pub max_points_per_sync: u64,
    pub points_cap_per_period: u64,
    pub period_secs: u32,
    pub valid_from: i64,
    pub valid_until: i64,
    pub event_id: [u8; 16],
    pub can_revoke: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tamaños de 02-cuentas (incluyen el discriminador de 8 bytes).
    #[test]
    fn account_sizes_match_spec() {
        assert_eq!(8 + Config::INIT_SPACE, 42);
        assert_eq!(8 + Organization::INIT_SPACE, 66);
        assert_eq!(8 + ProgramState::INIT_SPACE, 130);
        assert_eq!(8 + SchemaConfig::INIT_SPACE, 93);
        assert_eq!(8 + IssuerGrant::INIT_SPACE, 167);
        assert_eq!(8 + BatchRoot::INIT_SPACE, 146);
        assert_eq!(8 + StatusList::INIT_SPACE, 1_071);
        assert_eq!(8 + Member::INIT_SPACE, 105);
    }
}
