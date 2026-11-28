use anchor_lang::prelude::*;

/// Lista y orden de 03-instrucciones › Errores. Cada uno tiene al menos un uso.
#[error_code]
pub enum OqError {
    #[msg("Global pause is active")]
    ProgramPaused,
    #[msg("Organization is not active")]
    OrgInactive,
    #[msg("Program is not active")]
    ProgramInactive,
    #[msg("Signer is not authorized")]
    Unauthorized,
    #[msg("Invalid parameters")]
    InvalidParams,
    #[msg("Schema index out of range or out of order")]
    SchemaIndexOutOfRange,
    #[msg("Schema not allowed by this grant")]
    SchemaNotAllowed,
    #[msg("Schema is paused")]
    SchemaPaused,
    #[msg("Wrong anchor level for this operation")]
    WrongAnchorLevel,
    #[msg("Attestation data too large")]
    DataTooLarge,
    #[msg("Grant is revoked")]
    GrantRevoked,
    #[msg("Grant is not within its validity window")]
    GrantNotActive,
    #[msg("Event does not match the grant")]
    EventMismatch,
    #[msg("Facts cap for this period exceeded")]
    FactsCapExceeded,
    #[msg("Fact already issued")]
    DuplicateFact,
    #[msg("Fact not found")]
    FactNotFound,
    #[msg("Schema is not revocable")]
    NotRevocable,
    #[msg("Status list is full")]
    StatusListFull,
    #[msg("Status bit out of range")]
    BitOutOfRange,
    #[msg("Batch too large")]
    BatchTooLarge,
    #[msg("Points are disabled for this program")]
    PointsDisabled,
    #[msg("Grant cannot sync points")]
    PointsNotAllowed,
    #[msg("New total is lower than the synced total")]
    NonMonotonicTotal,
    #[msg("Sync delta exceeds max_points_per_sync")]
    SyncTooLarge,
    #[msg("Points cap for this period exceeded")]
    PointsCapExceeded,
    #[msg("Insufficient balance")]
    InsufficientBalance,
    #[msg("Expiry is disabled for this program")]
    ExpiryDisabled,
    #[msg("Member has not expired yet")]
    NotExpired,
    #[msg("Nothing to expire")]
    NothingToExpire,
    #[msg("Invalid SAS account")]
    InvalidSasAccount,
    #[msg("Math overflow")]
    MathOverflow,
}
