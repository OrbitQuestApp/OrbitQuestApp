use anchor_lang::prelude::*;

// ---------------------------------------------------------------- seeds (02-cuentas)
#[constant]
pub const CONFIG_SEED: &[u8] = b"config";
#[constant]
pub const ORG_SEED: &[u8] = b"org";
#[constant]
pub const PROG_SEED: &[u8] = b"prog";
#[constant]
pub const SAS_AUTH_SEED: &[u8] = b"sas_auth";
#[constant]
pub const SCHEMA_SEED: &[u8] = b"schema";
#[constant]
pub const GRANT_SEED: &[u8] = b"grant";
#[constant]
pub const BATCH_SEED: &[u8] = b"batch";
#[constant]
pub const STATUS_SEED: &[u8] = b"status";
#[constant]
pub const MEMBER_SEED: &[u8] = b"member";

// ---------------------------------------------------------------- limits (03-instrucciones)
#[constant]
pub const MAX_SCHEMAS: u8 = 64;
#[constant]
pub const MAX_ATTESTATION_DATA: u32 = 256;
#[constant]
pub const MAX_BATCH: u32 = 8_192;
#[constant]
pub const STATUS_LIST_BITS: u32 = 8_192;
pub const STATUS_LIST_BYTES: usize = (STATUS_LIST_BITS / 8) as usize;
#[constant]
pub const SECONDS_PER_DAY: i64 = 86_400;

/// `event_id = [0; 16]` = "sin evento" / "cualquier evento" en un grant.
pub const NO_EVENT: [u8; 16] = [0u8; 16];

// ---------------------------------------------------------------- formats (04-formatos)
pub const NONCE_DOMAIN: &[u8] = b"oq:att:v1";

// ---------------------------------------------------------------- SAS (D23)
pub const SAS_PROGRAM_ID: Pubkey = pubkey!("22zoJMtdu4tQc2PzL74ZUT7FrwgB1Udec8DdW4yw4BdG");
pub const SAS_CREDENTIAL_NAME: &str = "oq";
pub const SAS_SCHEMA_NAME_PREFIX: &str = "s";
pub const SAS_SCHEMA_VERSION: u8 = 1;
pub const SAS_CREDENTIAL_SEED: &[u8] = b"credential";
pub const SAS_SCHEMA_SEED: &[u8] = b"schema";
pub const SAS_ATTESTATION_SEED: &[u8] = b"attestation";
pub const SAS_EVENT_AUTHORITY_SEED: &[u8] = b"__event_authority";

/// Discriminadores (u8) de las instrucciones de SAS que usamos.
pub const SAS_IX_CREATE_CREDENTIAL: u8 = 0;
pub const SAS_IX_CREATE_SCHEMA: u8 = 1;
pub const SAS_IX_CREATE_ATTESTATION: u8 = 6;
pub const SAS_IX_CLOSE_ATTESTATION: u8 = 7;

// ---------------------------------------------------------------- enums guardados como u8
pub const ORG_ACTIVE: u8 = 0;
pub const ORG_SUSPENDED: u8 = 1;

pub const PROGRAM_ACTIVE: u8 = 0;
pub const PROGRAM_PAUSED: u8 = 1;
pub const PROGRAM_CLOSED: u8 = 2;

pub const KIND_MAX: u8 = 4; // 0 Loyalty .. 4 Custom
pub const MAX_IDENTITY_LEVEL: u8 = 3;

pub const EXPIRY_NONE: u8 = 0;
pub const EXPIRY_INACTIVITY: u8 = 1;

pub const FUNDING_PREPAID: u8 = 0;
pub const FUNDING_SPONSORED: u8 = 1;

pub const LEVEL_BATCH: u8 = 1;
pub const LEVEL_ATTESTATION: u8 = 3;
