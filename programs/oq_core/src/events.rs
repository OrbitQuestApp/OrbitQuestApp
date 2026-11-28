use anchor_lang::prelude::*;

#[event]
pub struct ConfigInitialized {
    pub admin: Pubkey,
}
#[event]
pub struct PausedSet {
    pub paused: bool,
}
#[event]
pub struct AdminChanged {
    pub old: Pubkey,
    pub new: Pubkey,
}
#[event]
pub struct OrgCreated {
    pub org: Pubkey,
    pub org_id: [u8; 16],
    pub authority: Pubkey,
}
#[event]
pub struct OrgStatusChanged {
    pub org: Pubkey,
    pub status: u8,
}
#[event]
pub struct OrgAuthorityChanged {
    pub org: Pubkey,
    pub old: Pubkey,
    pub new: Pubkey,
}
#[event]
pub struct ProgramCreated {
    pub org: Pubkey,
    pub program: Pubkey,
    pub prog_id: [u8; 16],
    pub sas_credential: Pubkey,
}
#[event]
pub struct ProgramUpdated {
    pub program: Pubkey,
}
#[event]
pub struct ProgramStatusChanged {
    pub program: Pubkey,
    pub status: u8,
}
#[event]
pub struct SchemaAdded {
    pub program: Pubkey,
    pub index: u8,
    pub anchor_level: u8,
    pub sas_schema: Pubkey,
}
#[event]
pub struct SchemaPaused {
    pub program: Pubkey,
    pub index: u8,
    pub paused: bool,
}
#[event]
pub struct GrantCreated {
    pub program: Pubkey,
    pub grant: Pubkey,
    pub signer: Pubkey,
}
#[event]
pub struct GrantUpdated {
    pub program: Pubkey,
    pub grant: Pubkey,
}
#[event]
pub struct GrantRevoked {
    pub program: Pubkey,
    pub grant: Pubkey,
    pub revoked_at: i64,
}
#[event]
pub struct AttestationIssued {
    pub program: Pubkey,
    pub schema_index: u8,
    pub subject: Pubkey,
    pub event_id: [u8; 16],
    pub attestation: Pubkey,
    pub issuer: Pubkey,
}
#[event]
pub struct AttestationRevoked {
    pub program: Pubkey,
    pub schema_index: u8,
    pub subject: Pubkey,
    pub event_id: [u8; 16],
    pub attestation: Pubkey,
    pub reason: u8,
}
#[event]
pub struct BatchCommitted {
    pub program: Pubkey,
    pub schema_index: u8,
    pub seq: u64,
    pub root: [u8; 32],
    pub count: u32,
    pub issuer: Pubkey,
    pub event_id: [u8; 16],
}
#[event]
pub struct StatusListCreated {
    pub program: Pubkey,
    pub list_index: u32,
}
#[event]
pub struct StatusBitsReserved {
    pub program: Pubkey,
    pub list_index: u32,
    pub from: u16,
    pub n: u16,
}
#[event]
pub struct BatchEntryRevoked {
    pub program: Pubkey,
    pub schema_index: u8,
    pub list_index: u32,
    pub bit: u16,
    pub reason: u8,
}
#[event]
pub struct PointsSynced {
    pub program: Pubkey,
    pub wallet: Pubkey,
    pub delta: u64,
    pub new_total: u64,
}
#[event]
pub struct Redeemed {
    pub program: Pubkey,
    pub wallet: Pubkey,
    pub amount: u64,
    pub redemption_id: [u8; 16],
}
#[event]
pub struct PointsExpired {
    pub program: Pubkey,
    pub wallet: Pubkey,
    pub amount: u64,
}
#[event]
pub struct PointsClawedBack {
    pub program: Pubkey,
    pub wallet: Pubkey,
    pub amount: u64,
    pub reason: u8,
}
