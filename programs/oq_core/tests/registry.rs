//! 06-tests › registry + correcciones D17–D29 que tocan registry.
mod common;

use anchor_lang::{AccountDeserialize, Discriminator};
use common::*;
use oq_core::{constants::*, error::OqError, state::*, UpdateProgramParams};
use solana_keypair::Keypair;
use solana_signer::Signer;

#[test]
fn full_setup_creates_everything() {
    let (env, issuer) = Env::full();
    let program: ProgramState = env.fetch(&env.program);
    assert_eq!(program.schema_count, 3);
    assert_eq!(program.org, env.org);
    assert_eq!(program.status, PROGRAM_ACTIVE);
    let grant: IssuerGrant = env.fetch(&grant_pda(&env.program, &issuer.pubkey()));
    assert_eq!(grant.schemas_bitmask, 0b111);
    assert_eq!(grant.period_start, T0);
}

// ------------------------------------------------------------ init_config
#[test]
fn init_config_only_upgrade_authority() {
    let mut env = Env::bare();
    let stranger = Keypair::new();
    env.svm.airdrop(&stranger.pubkey(), 1_000_000_000).unwrap();
    let i = env.ix_init_config(&stranger.pubkey());
    assert_oq(env.send(&[i], &[&stranger]), OqError::Unauthorized);

    let i = env.ix_init_config(&env.relayer.pubkey());
    let meta = assert_ok(env.send(&[i], &[]));
    assert_eq!(event_count(&meta), 1);
    let config: Config = env.fetch(&config_pda());
    assert_eq!(config.admin, env.admin.pubkey());

    // Solo una vez.
    let i = env.ix_init_config(&env.relayer.pubkey());
    assert!(env.send(&[i], &[]).is_err());
}

#[test]
fn set_paused_and_admin_only_admin() {
    let mut env = Env::new();
    let i = env.ix_set_paused(&env.org_auth.pubkey(), true);
    assert_oq(env.send(&[i], &[&clone(&env.org_auth)]), OqError::Unauthorized);

    let i = env.ix_set_paused(&env.admin.pubkey(), true);
    assert_ok(env.send(&[i], &[&clone(&env.admin)]));
    assert!(env.fetch::<Config>(&config_pda()).paused);

    let new_admin = Keypair::new();
    let i = env.ix_set_admin(&env.admin.pubkey(), new_admin.pubkey());
    assert_ok(env.send(&[i], &[&clone(&env.admin)]));
    let i = env.ix_set_paused(&env.admin.pubkey(), false);
    assert_oq(env.send(&[i], &[&clone(&env.admin)]), OqError::Unauthorized);
}

// ------------------------------------------------------------ create_org
#[test]
fn create_org_only_admin_and_no_duplicates() {
    let mut env = Env::new();
    let i = env.ix_create_org_by(&env.org_auth.pubkey(), [9u8; 16]);
    assert_oq(env.send(&[i], &[&clone(&env.org_auth)]), OqError::Unauthorized);

    // Duplicado (la org de Env::new ya existe).
    let i = env.ix_create_org(env.org_id);
    assert!(env.send(&[i], &[&clone(&env.admin)]).is_err());

    let org: Organization = env.fetch(&env.org);
    assert_eq!(org.authority, env.org_auth.pubkey());
    assert_eq!(org.created_at, T0);
}

#[test]
fn set_org_status_validates() {
    let mut env = Env::new();
    let i = env.ix_set_org_status(7);
    assert_oq(env.send(&[i], &[&clone(&env.admin)]), OqError::InvalidParams);
    let i = env.ix_set_org_status(ORG_SUSPENDED);
    assert_ok(env.send(&[i], &[&clone(&env.admin)]));
    assert_eq!(env.fetch::<Organization>(&env.org).status, ORG_SUSPENDED);
}

#[test]
fn set_org_authority_applies_to_all_programs() {
    let mut env = Env::new();
    let stranger = Keypair::new();
    let i = env.ix_set_org_authority(&stranger.pubkey(), stranger.pubkey());
    assert_oq(env.send(&[i], &[&stranger]), OqError::Unauthorized);

    let new_auth = Keypair::new();
    let i = env.ix_set_org_authority(&env.org_auth.pubkey(), new_auth.pubkey());
    assert_ok(env.send(&[i], &[&clone(&env.org_auth)]));

    // La llave antigua ya no administra; la nueva sí (D17).
    let i = env.ix_set_program_status(PROGRAM_PAUSED);
    assert_oq(env.send(&[i], &[&clone(&env.org_auth)]), OqError::Unauthorized);
    env.org_auth = new_auth;
    let i = env.ix_set_program_status(PROGRAM_PAUSED);
    assert_ok(env.send(&[i], &[&clone(&env.org_auth)]));

    // config.admin también puede cambiarla.
    let other = Keypair::new();
    let i = env.ix_set_org_authority(&env.admin.pubkey(), other.pubkey());
    assert_ok(env.send(&[i], &[&clone(&env.admin)]));
}

// ------------------------------------------------------------ create_program
#[test]
fn create_program_creates_sas_credential() {
    let env = Env::new();
    let sas_auth = sas_auth_pda(&env.program);
    let cred = env.svm.get_account(&env.credential()).unwrap();
    assert_eq!(cred.owner, SAS_PROGRAM_ID);
    // Layout SAS Credential: disc(1) + authority(32) + name(4+len) + signers(4+32n).
    let d = &cred.data;
    assert_eq!(&d[1..33], sas_auth.as_ref());
    let name_len = u32::from_le_bytes(d[33..37].try_into().unwrap()) as usize;
    assert_eq!(&d[37..37 + name_len], SAS_CREDENTIAL_NAME.as_bytes());
    let s = 37 + name_len;
    assert_eq!(u32::from_le_bytes(d[s..s + 4].try_into().unwrap()), 1);
    assert_eq!(&d[s + 4..s + 36], sas_auth.as_ref());
    // Tamaño documentado en 06-tests (75 bytes).
    assert_eq!(d.len(), 75);
}

#[test]
fn create_program_validations() {
    let mut env = Env::new();
    let mut p = default_program_params();
    p.expiry_days = 0;
    let i = env.ix_create_program([3u8; 16], p);
    assert_oq(env.send(&[i], &[&clone(&env.org_auth)]), OqError::InvalidParams);

    for bad in [
        ProgramParams { expiry_mode: 2, ..default_program_params() },
        ProgramParams { min_identity_level: 4, ..default_program_params() },
        ProgramParams { funding: 2, ..default_program_params() },
        ProgramParams { kind: 5, ..default_program_params() },
    ] {
        let i = env.ix_create_program([3u8; 16], bad);
        assert_oq(env.send(&[i], &[&clone(&env.org_auth)]), OqError::InvalidParams);
    }

    let stranger = Keypair::new();
    let i = env.ix_create_program_by(&stranger.pubkey(), [3u8; 16], default_program_params());
    assert_oq(env.send(&[i], &[&stranger]), OqError::Unauthorized);
}

#[test]
fn update_program_keeps_kind() {
    let mut env = Env::new();
    let i = env.ix_update_program(UpdateProgramParams {
        min_identity_level: 2,
        points_enabled: false,
        expiry_mode: EXPIRY_NONE,
        expiry_days: 0,
        funding: FUNDING_SPONSORED,
    });
    assert_ok(env.send(&[i], &[&clone(&env.org_auth)]));
    let p: ProgramState = env.fetch(&env.program);
    assert_eq!(p.kind, 0);
    assert_eq!(p.min_identity_level, 2);
    assert!(!p.points_enabled);
    assert_eq!(p.funding, FUNDING_SPONSORED);

    let i = env.ix_update_program(UpdateProgramParams {
        min_identity_level: 0,
        points_enabled: true,
        expiry_mode: EXPIRY_INACTIVITY,
        expiry_days: 0,
        funding: 0,
    });
    assert_oq(env.send(&[i], &[&clone(&env.org_auth)]), OqError::InvalidParams);
}

// ------------------------------------------------------------ add_schema
#[test]
fn add_schema_validations() {
    let mut env = Env::new();
    // Fuera de orden.
    let i = env.ix_add_schema(1, LEVEL_BATCH, 0, true, None);
    assert_oq(env.send(&[i], &[&clone(&env.org_auth)]), OqError::SchemaIndexOutOfRange);
    // Índice 64.
    let i = env.ix_add_schema(64, LEVEL_BATCH, 0, true, None);
    assert_oq(env.send(&[i], &[&clone(&env.org_auth)]), OqError::SchemaIndexOutOfRange);
    // Nivel 2 no existe en el MVP.
    let i = env.ix_add_schema(0, 2, 0, true, None);
    assert_oq(env.send(&[i], &[&clone(&env.org_auth)]), OqError::WrongAnchorLevel);
    // expiry_secs negativo.
    let i = env.ix_add_schema(0, LEVEL_BATCH, -1, true, None);
    assert_oq(env.send(&[i], &[&clone(&env.org_auth)]), OqError::InvalidParams);
    // Nivel 3 sin args.
    let i = env.ix_add_schema(0, LEVEL_ATTESTATION, 0, true, None);
    assert_oq(env.send(&[i], &[&clone(&env.org_auth)]), OqError::InvalidParams);

    // Nivel 3 crea el schema SAS en ["schema", credential, "s0", [1]] (D23).
    env.add_schema(0, LEVEL_ATTESTATION, 3600, true);
    let schema: SchemaConfig = env.fetch(&schema_pda(&env.program, 0));
    assert_eq!(schema.sas_schema, env.sas_schema(0));
    let sas_schema = env.svm.get_account(&env.sas_schema(0)).unwrap();
    assert_eq!(sas_schema.owner, SAS_PROGRAM_ID);

    // Nivel 1 no crea nada en SAS.
    env.add_schema(1, LEVEL_BATCH, 0, true);
    let schema: SchemaConfig = env.fetch(&schema_pda(&env.program, 1));
    assert_eq!(schema.sas_schema, anchor_lang::prelude::Pubkey::default());
    assert_eq!(env.fetch::<ProgramState>(&env.program).schema_count, 2);
}

// ------------------------------------------------------------ create_grant
#[test]
fn create_grant_validations() {
    let (mut env, _) = Env::full();
    let k = Keypair::new().pubkey();
    // Bit 3 >= schema_count (3).
    let i = env.ix_create_grant(&k, default_grant_params(0b1000));
    assert_oq(env.send(&[i], &[&clone(&env.org_auth)]), OqError::InvalidParams);
    // valid_from >= valid_until.
    let mut p = default_grant_params(0b1);
    p.valid_until = p.valid_from;
    let i = env.ix_create_grant(&k, p);
    assert_oq(env.send(&[i], &[&clone(&env.org_auth)]), OqError::InvalidParams);
    // period_secs = 0.
    let mut p = default_grant_params(0b1);
    p.period_secs = 0;
    let i = env.ix_create_grant(&k, p);
    assert_oq(env.send(&[i], &[&clone(&env.org_auth)]), OqError::InvalidParams);
    // Solo org.authority.
    let stranger = Keypair::new();
    let i = env.ix_create_grant_by(&stranger.pubkey(), &k, default_grant_params(1));
    assert_oq(env.send(&[i], &[&stranger]), OqError::Unauthorized);
}

#[test]
fn update_grant_does_not_reset_counters() {
    let (mut env, issuer) = Env::full();
    let subject = Keypair::new().pubkey();
    let i = env.ix_issue_attestation(&issuer.pubkey(), 1, subject, NO_EVENT, vec![1]);
    assert_ok(env.send(&[i], &[&issuer]));

    env.set_time(T0 + 100);
    let i = env.ix_update_grant(&issuer.pubkey(), 20, 2_000, 9_000, 3_600);
    assert_ok(env.send(&[i], &[&clone(&env.org_auth)]));
    let g: IssuerGrant = env.fetch(&grant_pda(&env.program, &issuer.pubkey()));
    assert_eq!(g.facts_used_in_period, 1);
    assert_eq!(g.period_start, T0);
    assert_eq!(g.facts_cap_per_period, 20);
    assert_eq!(g.period_secs, 3_600);
    // Inmutables (D18): sin cambios.
    assert_eq!(g.schemas_bitmask, 0b111);
    assert!(g.can_revoke);

    let i = env.ix_update_grant(&issuer.pubkey(), 20, 2_000, 9_000, 0);
    assert_oq(env.send(&[i], &[&clone(&env.org_auth)]), OqError::InvalidParams);
}

// ------------------------------------------------------------ revoke_grant
#[test]
fn revoke_grant_blocks_everything_and_is_final() {
    let (mut env, issuer) = Env::full();
    env.set_time(T0 + 50);
    let i = env.ix_revoke_grant(&issuer.pubkey());
    let meta = assert_ok(env.send(&[i], &[&clone(&env.org_auth)]));
    assert_eq!(event_count(&meta), 1);

    let subject = Keypair::new().pubkey();
    let i = env.ix_issue_attestation(&issuer.pubkey(), 1, subject, NO_EVENT, vec![1]);
    assert_oq(env.send(&[i], &[&issuer]), OqError::GrantRevoked);
    let i = env.ix_sync(&issuer.pubkey(), subject, 10);
    assert_oq(env.send(&[i], &[&issuer]), OqError::GrantRevoked);
    let i = env.ix_update_grant(&issuer.pubkey(), 1, 1, 1, 1);
    assert_oq(env.send(&[i], &[&clone(&env.org_auth)]), OqError::GrantRevoked);

    // D28: revocar dos veces falla y revoked_at no cambia.
    env.set_time(T0 + 999);
    let i = env.ix_revoke_grant(&issuer.pubkey());
    assert_oq(env.send(&[i], &[&clone(&env.org_auth)]), OqError::GrantRevoked);
    let g: IssuerGrant = env.fetch(&grant_pda(&env.program, &issuer.pubkey()));
    assert_eq!(g.revoked_at, T0 + 50);
}

// ------------------------------------------------------------ Closed (D26)
#[test]
fn closed_program_is_terminal() {
    let (mut env, issuer) = Env::full();
    let subject = Keypair::new().pubkey();
    let i = env.ix_issue_attestation(&issuer.pubkey(), 1, subject, NO_EVENT, vec![1]);
    assert_ok(env.send(&[i], &[&issuer]));
    let i = env.ix_sync(&issuer.pubkey(), subject, 100);
    assert_ok(env.send(&[i], &[&issuer]));

    let i = env.ix_set_program_status(PROGRAM_CLOSED);
    assert_ok(env.send(&[i], &[&clone(&env.org_auth)]));
    let auth = clone(&env.org_auth);

    let i = env.ix_set_program_status(PROGRAM_ACTIVE);
    assert_oq(env.send(&[i], &[&auth]), OqError::ProgramInactive);
    let i = env.ix_create_grant(&Keypair::new().pubkey(), default_grant_params(1));
    assert_oq(env.send(&[i], &[&auth]), OqError::ProgramInactive);
    let i = env.ix_add_schema(3, LEVEL_BATCH, 0, true, None);
    assert_oq(env.send(&[i], &[&auth]), OqError::ProgramInactive);
    let i = env.ix_update_grant(&issuer.pubkey(), 1, 1, 1, 1);
    assert_oq(env.send(&[i], &[&auth]), OqError::ProgramInactive);
    let i = env.ix_set_schema_paused(0, true);
    assert_oq(env.send(&[i], &[&auth]), OqError::ProgramInactive);
    let i = env.ix_create_status_list(1);
    assert_oq(env.send(&[i], &[&auth]), OqError::ProgramInactive);
    let i = env.ix_issue_attestation(&issuer.pubkey(), 1, Keypair::new().pubkey(), NO_EVENT, vec![1]);
    assert_oq(env.send(&[i], &[&issuer]), OqError::ProgramInactive);

    // Revocaciones, clawback y revoke_grant siguen funcionando.
    let i = env.ix_revoke_attestation(&auth.pubkey(), false, 1, subject, NO_EVENT);
    assert_ok(env.send(&[i], &[&auth]));
    let i = env.ix_clawback(&auth.pubkey(), &subject, 10);
    assert_ok(env.send(&[i], &[&auth]));
    let i = env.ix_revoke_grant(&issuer.pubkey());
    assert_ok(env.send(&[i], &[&auth]));
}

// ------------------------------------------------------------ seguridad general
#[test]
fn cross_tenant_accounts_fail_on_seeds() {
    let (mut env, _) = Env::full();
    // Segunda org con su propio programa.
    let i = env.ix_create_org([7u8; 16]);
    assert_ok(env.send(&[i], &[&clone(&env.admin)]));
    let org_b = org_pda(&[7u8; 16]);
    let prog_b = program_pda(&org_b, &[8u8; 16]);
    let saved = (env.org, env.program);
    env.org = org_b;
    env.program = prog_b;
    let i = env.ix_create_program([8u8; 16], default_program_params());
    assert_ok(env.send(&[i], &[&clone(&env.org_auth)]));
    env.org = saved.0;
    env.program = saved.1;

    // Pasar la org A con el programa B → falla en seeds.
    let mut i = env.ix_set_program_status(PROGRAM_PAUSED);
    i.accounts[1].pubkey = prog_b;
    assert_err(env.send(&[i], &[&clone(&env.org_auth)]), CONSTRAINT_SEEDS);
}

#[test]
fn account_discriminators_are_distinct() {
    let d = [
        Config::DISCRIMINATOR,
        Organization::DISCRIMINATOR,
        ProgramState::DISCRIMINATOR,
        SchemaConfig::DISCRIMINATOR,
        IssuerGrant::DISCRIMINATOR,
        BatchRoot::DISCRIMINATOR,
        StatusList::DISCRIMINATOR,
        Member::DISCRIMINATOR,
    ];
    for (i, a) in d.iter().enumerate() {
        for b in &d[i + 1..] {
            assert_ne!(a, b);
        }
    }
    let _ = <Config as AccountDeserialize>::try_deserialize;
}
