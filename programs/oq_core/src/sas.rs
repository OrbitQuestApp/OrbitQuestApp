//! CPIs a Solana Attestation Service. Siempre firma `sas_auth` (regla 5, D10).
//! Formato de instrucción SAS: discriminador u8 + args borsh.

use anchor_lang::{
    prelude::*,
    solana_program::{
        instruction::{AccountMeta, Instruction},
        program::invoke_signed,
    },
};

use crate::{constants::*, state::SasSchemaArgs};

pub fn credential_pda(sas_auth: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(
        &[
            SAS_CREDENTIAL_SEED,
            sas_auth.as_ref(),
            SAS_CREDENTIAL_NAME.as_bytes(),
        ],
        &SAS_PROGRAM_ID,
    )
    .0
}

pub fn schema_name(index: u8) -> String {
    format!("{}{}", SAS_SCHEMA_NAME_PREFIX, index)
}

pub fn schema_pda(credential: &Pubkey, index: u8) -> Pubkey {
    Pubkey::find_program_address(
        &[
            SAS_SCHEMA_SEED,
            credential.as_ref(),
            schema_name(index).as_bytes(),
            &[SAS_SCHEMA_VERSION],
        ],
        &SAS_PROGRAM_ID,
    )
    .0
}

pub fn attestation_pda(credential: &Pubkey, schema: &Pubkey, nonce: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(
        &[
            SAS_ATTESTATION_SEED,
            credential.as_ref(),
            schema.as_ref(),
            nonce.as_ref(),
        ],
        &SAS_PROGRAM_ID,
    )
    .0
}

fn ix(data: Vec<u8>, accounts: Vec<AccountMeta>) -> Instruction {
    Instruction {
        program_id: SAS_PROGRAM_ID,
        accounts,
        data,
    }
}

/// `CreateCredential { name, signers }` con authority = único signer = `sas_auth`.
pub fn create_credential<'info>(
    payer: &AccountInfo<'info>,
    credential: &AccountInfo<'info>,
    sas_auth: &AccountInfo<'info>,
    system_program: &AccountInfo<'info>,
    sas_program: &AccountInfo<'info>,
    signer_seeds: &[&[u8]],
) -> Result<()> {
    let mut data = vec![SAS_IX_CREATE_CREDENTIAL];
    SAS_CREDENTIAL_NAME.to_string().serialize(&mut data)?;
    vec![sas_auth.key()].serialize(&mut data)?;
    let instruction = ix(
        data,
        vec![
            AccountMeta::new(payer.key(), true),
            AccountMeta::new(credential.key(), false),
            AccountMeta::new_readonly(sas_auth.key(), true),
            AccountMeta::new_readonly(system_program.key(), false),
        ],
    );
    invoke_signed(
        &instruction,
        &[
            payer.clone(),
            credential.clone(),
            sas_auth.clone(),
            system_program.clone(),
            sas_program.clone(),
        ],
        &[signer_seeds],
    )?;
    Ok(())
}

/// `CreateSchema { name, description, layout, field_names }` (versión 1).
#[allow(clippy::too_many_arguments)]
pub fn create_schema<'info>(
    payer: &AccountInfo<'info>,
    sas_auth: &AccountInfo<'info>,
    credential: &AccountInfo<'info>,
    schema: &AccountInfo<'info>,
    system_program: &AccountInfo<'info>,
    sas_program: &AccountInfo<'info>,
    index: u8,
    args: &SasSchemaArgs,
    signer_seeds: &[&[u8]],
) -> Result<()> {
    let mut data = vec![SAS_IX_CREATE_SCHEMA];
    schema_name(index).serialize(&mut data)?;
    args.description.serialize(&mut data)?;
    args.layout.serialize(&mut data)?;
    args.field_names.serialize(&mut data)?;
    let instruction = ix(
        data,
        vec![
            AccountMeta::new(payer.key(), true),
            AccountMeta::new_readonly(sas_auth.key(), true),
            AccountMeta::new_readonly(credential.key(), false),
            AccountMeta::new(schema.key(), false),
            AccountMeta::new_readonly(system_program.key(), false),
        ],
    );
    invoke_signed(
        &instruction,
        &[
            payer.clone(),
            sas_auth.clone(),
            credential.clone(),
            schema.clone(),
            system_program.clone(),
            sas_program.clone(),
        ],
        &[signer_seeds],
    )?;
    Ok(())
}

/// `CreateAttestation { nonce, data, expiry }`.
#[allow(clippy::too_many_arguments)]
pub fn create_attestation<'info>(
    payer: &AccountInfo<'info>,
    sas_auth: &AccountInfo<'info>,
    credential: &AccountInfo<'info>,
    schema: &AccountInfo<'info>,
    attestation: &AccountInfo<'info>,
    system_program: &AccountInfo<'info>,
    sas_program: &AccountInfo<'info>,
    nonce: &Pubkey,
    attestation_data: &[u8],
    expiry: i64,
    signer_seeds: &[&[u8]],
) -> Result<()> {
    let mut data = vec![SAS_IX_CREATE_ATTESTATION];
    nonce.serialize(&mut data)?;
    attestation_data.to_vec().serialize(&mut data)?;
    expiry.serialize(&mut data)?;
    let instruction = ix(
        data,
        vec![
            AccountMeta::new(payer.key(), true),
            AccountMeta::new_readonly(sas_auth.key(), true),
            AccountMeta::new_readonly(credential.key(), false),
            AccountMeta::new_readonly(schema.key(), false),
            AccountMeta::new(attestation.key(), false),
            AccountMeta::new_readonly(system_program.key(), false),
        ],
    );
    invoke_signed(
        &instruction,
        &[
            payer.clone(),
            sas_auth.clone(),
            credential.clone(),
            schema.clone(),
            attestation.clone(),
            system_program.clone(),
            sas_program.clone(),
        ],
        &[signer_seeds],
    )?;
    Ok(())
}

/// `CloseAttestation`: el rent va a `payer`.
#[allow(clippy::too_many_arguments)]
pub fn close_attestation<'info>(
    payer: &AccountInfo<'info>,
    sas_auth: &AccountInfo<'info>,
    credential: &AccountInfo<'info>,
    attestation: &AccountInfo<'info>,
    event_authority: &AccountInfo<'info>,
    system_program: &AccountInfo<'info>,
    sas_program: &AccountInfo<'info>,
    signer_seeds: &[&[u8]],
) -> Result<()> {
    let instruction = ix(
        vec![SAS_IX_CLOSE_ATTESTATION],
        vec![
            AccountMeta::new(payer.key(), true),
            AccountMeta::new_readonly(sas_auth.key(), true),
            AccountMeta::new_readonly(credential.key(), false),
            AccountMeta::new(attestation.key(), false),
            AccountMeta::new_readonly(event_authority.key(), false),
            AccountMeta::new_readonly(system_program.key(), false),
            AccountMeta::new_readonly(sas_program.key(), false),
        ],
    );
    invoke_signed(
        &instruction,
        &[
            payer.clone(),
            sas_auth.clone(),
            credential.clone(),
            attestation.clone(),
            event_authority.clone(),
            system_program.clone(),
            sas_program.clone(),
        ],
        &[signer_seeds],
    )?;
    Ok(())
}
