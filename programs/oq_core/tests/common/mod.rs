//! Helpers de tests (LiteSVM + SAS real de mainnet en `tests/fixtures/sas.so`).
#![allow(dead_code)]

use anchor_lang::{
    prelude::{Clock, Pubkey},
    solana_program::{instruction::Instruction, system_program},
    AccountDeserialize, InstructionData, ToAccountMetas,
};
use litesvm::LiteSVM;
use oq_core::{accounts as acc, constants::*, error::OqError, instruction as ix, state::*};
use solana_keypair::Keypair;
use solana_message::{Message, VersionedMessage};
use solana_signer::Signer;
use solana_transaction::versioned::VersionedTransaction;

pub const T0: i64 = 1_764_300_000;
pub const DAY: i64 = 86_400;

pub fn pda(seeds: &[&[u8]]) -> Pubkey {
    Pubkey::find_program_address(seeds, &oq_core::ID).0
}
pub fn config_pda() -> Pubkey {
    pda(&[CONFIG_SEED])
}
pub fn org_pda(org_id: &[u8; 16]) -> Pubkey {
    pda(&[ORG_SEED, org_id])
}
pub fn program_pda(org: &Pubkey, prog_id: &[u8; 16]) -> Pubkey {
    pda(&[PROG_SEED, org.as_ref(), prog_id])
}
pub fn sas_auth_pda(program: &Pubkey) -> Pubkey {
    pda(&[SAS_AUTH_SEED, program.as_ref()])
}
pub fn schema_pda(program: &Pubkey, index: u8) -> Pubkey {
    pda(&[SCHEMA_SEED, program.as_ref(), &[index]])
}
pub fn grant_pda(program: &Pubkey, signer: &Pubkey) -> Pubkey {
    pda(&[GRANT_SEED, program.as_ref(), signer.as_ref()])
}
pub fn batch_pda(program: &Pubkey, index: u8, seq: u64) -> Pubkey {
    pda(&[BATCH_SEED, program.as_ref(), &[index], &seq.to_le_bytes()])
}
pub fn status_pda(program: &Pubkey, list: u32) -> Pubkey {
    pda(&[STATUS_SEED, program.as_ref(), &list.to_le_bytes()])
}
pub fn member_pda(program: &Pubkey, wallet: &Pubkey) -> Pubkey {
    pda(&[MEMBER_SEED, program.as_ref(), wallet.as_ref()])
}
pub fn sas_event_authority() -> Pubkey {
    Pubkey::find_program_address(&[SAS_EVENT_AUTHORITY_SEED], &SAS_PROGRAM_ID).0
}

/// Código de error custom (Anchor: 6000 + índice del enum; constraints 2000+).
pub fn oq(e: OqError) -> u32 {
    6000 + e as u32
}
pub const CONSTRAINT_SEEDS: u32 = 2006;
pub const ACCOUNT_NOT_INITIALIZED: u32 = 3012;

pub type TxResult = Result<litesvm::types::TransactionMetadata, String>;

/// Extrae `Custom(n)` del error de la transacción.
pub fn code(res: &TxResult) -> Option<u32> {
    let e = res.as_ref().err()?;
    let i = e.find("Custom(")? + 7;
    let j = e[i..].find(')')? + i;
    e[i..j].parse().ok()
}

#[track_caller]
pub fn assert_err(res: TxResult, expected: u32) {
    assert_eq!(code(&res), Some(expected), "resultado: {:?}", res.err());
}

#[track_caller]
pub fn assert_oq(res: TxResult, e: OqError) {
    let name = format!("{:?}", e);
    assert_eq!(code(&res), Some(oq(e)), "esperaba {name}, resultado: {:?}", res.err());
}

#[track_caller]
pub fn assert_ok(res: TxResult) -> litesvm::types::TransactionMetadata {
    match res {
        Ok(m) => m,
        Err(e) => panic!("tx falló: {e}"),
    }
}

/// Cuenta los eventos de Anchor (`Program data:`) en los logs.
pub fn event_count(meta: &litesvm::types::TransactionMetadata) -> usize {
    meta.logs
        .iter()
        .filter(|l| l.starts_with("Program data: "))
        .count()
}

pub fn default_program_params() -> ProgramParams {
    ProgramParams {
        kind: 0,
        min_identity_level: 0,
        points_enabled: true,
        expiry_mode: EXPIRY_INACTIVITY,
        expiry_days: 30,
        funding: FUNDING_PREPAID,
    }
}

pub fn default_grant_params(mask: u64) -> GrantParams {
    GrantParams {
        schemas_bitmask: mask,
        facts_cap_per_period: 10,
        points_allowed: true,
        max_points_per_sync: 1_000,
        points_cap_per_period: 5_000,
        period_secs: DAY as u32,
        valid_from: T0 - 10,
        valid_until: T0 + 30 * DAY,
        event_id: NO_EVENT,
        can_revoke: true,
    }
}

/// Layout SAS de un solo campo u8 (tipo 0).
pub fn sas_args() -> SasSchemaArgs {
    SasSchemaArgs {
        description: "test".into(),
        layout: vec![0],
        field_names: vec!["level".into()],
    }
}

pub struct Env {
    pub svm: LiteSVM,
    /// Relayer de OrbitQuest: fee payer y rent (D8). También es el deployer.
    pub relayer: Keypair,
    pub admin: Keypair,
    pub org_auth: Keypair,
    pub org_id: [u8; 16],
    pub org: Pubkey,
    pub prog_id: [u8; 16],
    pub program: Pubkey,
}

impl Env {
    /// SVM con oq_core + SAS, `Config` inicializado y reloj en `T0`.
    pub fn bare() -> Self {
        let mut svm = LiteSVM::new();
        let oq_bytes = include_bytes!("../../../../target/deploy/oq_core.so");
        svm.add_program(oq_core::ID, oq_bytes).unwrap();
        let sas_bytes = include_bytes!("../../../../tests/fixtures/sas.so");
        svm.add_program(SAS_PROGRAM_ID, sas_bytes).unwrap();

        let relayer = Keypair::new();
        let admin = Keypair::new();
        let org_auth = Keypair::new();
        for k in [&relayer, &admin, &org_auth] {
            svm.airdrop(&k.pubkey(), 100_000_000_000).unwrap();
        }

        // ProgramData: upgrade authority = relayer (deployer).
        let (pd, _) = Pubkey::find_program_address(
            &[oq_core::ID.as_ref()],
            &anchor_lang::solana_program::bpf_loader_upgradeable::ID,
        );
        let mut a = svm.get_account(&pd).unwrap();
        a.data[12] = 1;
        a.data[13..45].copy_from_slice(relayer.pubkey().as_ref());
        svm.set_account(pd, a).unwrap();

        let mut env = Env {
            svm,
            relayer,
            admin,
            org_auth,
            org_id: [1u8; 16],
            org: Pubkey::default(),
            prog_id: [2u8; 16],
            program: Pubkey::default(),
        };
        env.org = org_pda(&env.org_id);
        env.program = program_pda(&env.org, &env.prog_id);
        env.set_time(T0);
        env
    }

    /// `bare` + init_config + create_org + create_program.
    pub fn new() -> Self {
        Self::with_params(default_program_params())
    }

    pub fn with_params(params: ProgramParams) -> Self {
        let mut env = Self::bare();
        let i = env.ix_init_config(&env.relayer.pubkey());
        assert_ok(env.send(&[i], &[]));
        let i = env.ix_create_org(env.org_id);
        assert_ok(env.send(&[i], &[&clone(&env.admin)]));
        let i = env.ix_create_program(env.prog_id, params);
        assert_ok(env.send(&[i], &[&clone(&env.org_auth)]));
        env
    }

    /// Programa con schemas 0 = nivel 1 revocable, 1 = nivel 3 revocable,
    /// 2 = nivel 3 no revocable; status list 0; un grant `issuer` con los tres.
    pub fn full() -> (Self, Keypair) {
        let mut env = Self::new();
        env.add_schema(0, LEVEL_BATCH, 0, true);
        env.add_schema(1, LEVEL_ATTESTATION, 0, true);
        env.add_schema(2, LEVEL_ATTESTATION, 0, false);
        let i = env.ix_create_status_list(0);
        assert_ok(env.send(&[i], &[&clone(&env.org_auth)]));
        let issuer = Keypair::new();
        env.create_grant(&issuer.pubkey(), default_grant_params(0b111));
        (env, issuer)
    }

    pub fn set_time(&mut self, ts: i64) {
        let mut c: Clock = self.svm.get_sysvar();
        c.unix_timestamp = ts;
        self.svm.set_sysvar(&c);
    }

    pub fn send(&mut self, ixs: &[Instruction], signers: &[&Keypair]) -> TxResult {
        let bh = self.svm.latest_blockhash();
        let msg = Message::new_with_blockhash(ixs, Some(&self.relayer.pubkey()), &bh);
        let mut all: Vec<&Keypair> = vec![&self.relayer];
        for s in signers {
            if s.pubkey() != self.relayer.pubkey() && !all.iter().any(|k| k.pubkey() == s.pubkey()) {
                all.push(s);
            }
        }
        let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &all).unwrap();
        let res = self.svm.send_transaction(tx);
        self.svm.expire_blockhash();
        res.map_err(|e| format!("{:?} | logs: {:#?}", e.err, e.meta.logs))
    }

    pub fn fetch<T: AccountDeserialize>(&self, addr: &Pubkey) -> T {
        let a = self.svm.get_account(addr).expect("cuenta inexistente");
        T::try_deserialize(&mut a.data.as_slice()).unwrap()
    }

    pub fn exists(&self, addr: &Pubkey) -> bool {
        self.svm
            .get_account(addr)
            .map(|a| a.lamports > 0)
            .unwrap_or(false)
    }

    pub fn lamports(&self, addr: &Pubkey) -> u64 {
        self.svm.get_account(addr).map(|a| a.lamports).unwrap_or(0)
    }

    pub fn credential(&self) -> Pubkey {
        oq_core::sas::credential_pda(&sas_auth_pda(&self.program))
    }

    pub fn sas_schema(&self, index: u8) -> Pubkey {
        oq_core::sas::schema_pda(&self.credential(), index)
    }

    pub fn attestation(&self, index: u8, subject: &Pubkey, event_id: &[u8; 16]) -> Pubkey {
        let nonce = oq_core::utils::attestation_nonce(&self.program, index, subject, event_id);
        oq_core::sas::attestation_pda(&self.credential(), &self.sas_schema(index), &nonce)
    }

    // ------------------------------------------------------------ setup shortcuts
    pub fn add_schema(&mut self, index: u8, level: u8, expiry_secs: i64, revocable: bool) {
        let args = (level == LEVEL_ATTESTATION).then(sas_args);
        let i = self.ix_add_schema(index, level, expiry_secs, revocable, args);
        assert_ok(self.send(&[i], &[&clone(&self.org_auth)]));
    }

    pub fn create_grant(&mut self, signer: &Pubkey, params: GrantParams) {
        let i = self.ix_create_grant(signer, params);
        assert_ok(self.send(&[i], &[&clone(&self.org_auth)]));
    }

    // ------------------------------------------------------------ instruction builders
    pub fn ix_init_config(&self, admin_payer: &Pubkey) -> Instruction {
        let (pd, _) = Pubkey::find_program_address(
            &[oq_core::ID.as_ref()],
            &anchor_lang::solana_program::bpf_loader_upgradeable::ID,
        );
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::InitConfig {
                admin: self.admin.pubkey(),
            }
            .data(),
            acc::InitConfig {
                payer: *admin_payer,
                config: config_pda(),
                this_program: oq_core::ID,
                program_data: pd,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
        )
    }

    pub fn ix_set_paused(&self, admin: &Pubkey, paused: bool) -> Instruction {
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::SetPaused { paused }.data(),
            acc::AdminConfig {
                config: config_pda(),
                admin: *admin,
            }
            .to_account_metas(None),
        )
    }

    pub fn ix_set_admin(&self, admin: &Pubkey, new_admin: Pubkey) -> Instruction {
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::SetAdmin { new_admin }.data(),
            acc::AdminConfig {
                config: config_pda(),
                admin: *admin,
            }
            .to_account_metas(None),
        )
    }

    pub fn ix_create_org(&self, org_id: [u8; 16]) -> Instruction {
        self.ix_create_org_by(&self.admin.pubkey(), org_id)
    }

    pub fn ix_create_org_by(&self, admin: &Pubkey, org_id: [u8; 16]) -> Instruction {
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::CreateOrg {
                org_id,
                authority: self.org_auth.pubkey(),
            }
            .data(),
            acc::CreateOrg {
                config: config_pda(),
                admin: *admin,
                payer: self.relayer.pubkey(),
                org: org_pda(&org_id),
                system_program: system_program::ID,
            }
            .to_account_metas(None),
        )
    }

    pub fn ix_set_org_status(&self, status: u8) -> Instruction {
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::SetOrgStatus { status }.data(),
            acc::SetOrgStatus {
                config: config_pda(),
                admin: self.admin.pubkey(),
                org: self.org,
            }
            .to_account_metas(None),
        )
    }

    pub fn ix_set_org_authority(&self, signer: &Pubkey, new: Pubkey) -> Instruction {
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::SetOrgAuthority { new }.data(),
            acc::SetOrgAuthority {
                config: config_pda(),
                org: self.org,
                signer: *signer,
            }
            .to_account_metas(None),
        )
    }

    pub fn ix_create_program(&self, prog_id: [u8; 16], params: ProgramParams) -> Instruction {
        self.ix_create_program_by(&self.org_auth.pubkey(), prog_id, params)
    }

    pub fn ix_create_program_by(
        &self,
        authority: &Pubkey,
        prog_id: [u8; 16],
        params: ProgramParams,
    ) -> Instruction {
        let program = program_pda(&self.org, &prog_id);
        let sas_auth = sas_auth_pda(&program);
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::CreateProgram { prog_id, params }.data(),
            acc::CreateProgram {
                org: self.org,
                authority: *authority,
                payer: self.relayer.pubkey(),
                program,
                sas_auth,
                sas_credential: oq_core::sas::credential_pda(&sas_auth),
                sas_program: SAS_PROGRAM_ID,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
        )
    }

    fn program_admin(&self, authority: &Pubkey) -> acc::ProgramAdmin {
        acc::ProgramAdmin {
            org: self.org,
            program: self.program,
            authority: *authority,
        }
    }

    pub fn ix_update_program(&self, params: oq_core::UpdateProgramParams) -> Instruction {
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::UpdateProgram { params }.data(),
            self.program_admin(&self.org_auth.pubkey())
                .to_account_metas(None),
        )
    }

    pub fn ix_set_program_status(&self, status: u8) -> Instruction {
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::SetProgramStatus { status }.data(),
            self.program_admin(&self.org_auth.pubkey())
                .to_account_metas(None),
        )
    }

    pub fn ix_add_schema(
        &self,
        index: u8,
        anchor_level: u8,
        expiry_secs: i64,
        revocable: bool,
        sas_schema_args: Option<SasSchemaArgs>,
    ) -> Instruction {
        let sas_schema = (anchor_level == LEVEL_ATTESTATION).then(|| self.sas_schema(index));
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::AddSchema {
                index,
                anchor_level,
                expiry_secs,
                revocable,
                sas_schema_args,
            }
            .data(),
            acc::AddSchema {
                org: self.org,
                program: self.program,
                authority: self.org_auth.pubkey(),
                payer: self.relayer.pubkey(),
                schema: schema_pda(&self.program, index),
                sas_auth: sas_auth_pda(&self.program),
                sas_credential: self.credential(),
                sas_schema,
                sas_program: SAS_PROGRAM_ID,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
        )
    }

    pub fn ix_set_schema_paused(&self, index: u8, paused: bool) -> Instruction {
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::SetSchemaPaused { index, paused }.data(),
            acc::SetSchemaPaused {
                org: self.org,
                program: self.program,
                authority: self.org_auth.pubkey(),
                schema: schema_pda(&self.program, index),
            }
            .to_account_metas(None),
        )
    }

    pub fn ix_create_grant(&self, signer: &Pubkey, params: GrantParams) -> Instruction {
        self.ix_create_grant_by(&self.org_auth.pubkey(), signer, params)
    }

    pub fn ix_create_grant_by(
        &self,
        authority: &Pubkey,
        signer: &Pubkey,
        params: GrantParams,
    ) -> Instruction {
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::CreateGrant {
                signer: *signer,
                params,
            }
            .data(),
            acc::CreateGrant {
                org: self.org,
                program: self.program,
                authority: *authority,
                payer: self.relayer.pubkey(),
                grant: grant_pda(&self.program, signer),
                system_program: system_program::ID,
            }
            .to_account_metas(None),
        )
    }

    fn grant_admin(&self, signer: &Pubkey) -> acc::GrantAdmin {
        acc::GrantAdmin {
            org: self.org,
            program: self.program,
            authority: self.org_auth.pubkey(),
            grant: grant_pda(&self.program, signer),
        }
    }

    pub fn ix_update_grant(&self, signer: &Pubkey, facts_cap: u32, max_pts: u64, pts_cap: u64, period: u32) -> Instruction {
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::UpdateGrant {
                facts_cap_per_period: facts_cap,
                max_points_per_sync: max_pts,
                points_cap_per_period: pts_cap,
                period_secs: period,
            }
            .data(),
            self.grant_admin(signer).to_account_metas(None),
        )
    }

    pub fn ix_revoke_grant(&self, signer: &Pubkey) -> Instruction {
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::RevokeGrant {}.data(),
            self.grant_admin(signer).to_account_metas(None),
        )
    }

    pub fn ix_issue_attestation(
        &self,
        issuer: &Pubkey,
        schema_index: u8,
        subject: Pubkey,
        event_id: [u8; 16],
        data: Vec<u8>,
    ) -> Instruction {
        let schema: SchemaConfig = self.fetch(&schema_pda(&self.program, schema_index));
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::IssueAttestation {
                schema_index,
                subject,
                event_id,
                data,
            }
            .data(),
            acc::IssueAttestation {
                config: config_pda(),
                org: self.org,
                program: self.program,
                schema: schema_pda(&self.program, schema_index),
                grant: grant_pda(&self.program, issuer),
                issuer: *issuer,
                payer: self.relayer.pubkey(),
                sas_auth: sas_auth_pda(&self.program),
                sas_credential: self.credential(),
                sas_schema: schema.sas_schema,
                attestation: self.attestation(schema_index, &subject, &event_id),
                sas_program: SAS_PROGRAM_ID,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
        )
    }

    pub fn ix_revoke_attestation(
        &self,
        signer: &Pubkey,
        with_grant: bool,
        schema_index: u8,
        subject: Pubkey,
        event_id: [u8; 16],
    ) -> Instruction {
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::RevokeAttestation {
                schema_index,
                subject,
                event_id,
                reason: 1,
            }
            .data(),
            acc::RevokeAttestation {
                org: self.org,
                program: self.program,
                schema: schema_pda(&self.program, schema_index),
                grant: with_grant.then(|| grant_pda(&self.program, signer)),
                signer: *signer,
                payer: self.relayer.pubkey(),
                sas_auth: sas_auth_pda(&self.program),
                sas_credential: self.credential(),
                attestation: self.attestation(schema_index, &subject, &event_id),
                sas_event_authority: sas_event_authority(),
                sas_program: SAS_PROGRAM_ID,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
        )
    }

    pub fn ix_create_status_list(&self, list_index: u32) -> Instruction {
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::CreateStatusList { list_index }.data(),
            acc::CreateStatusList {
                org: self.org,
                program: self.program,
                authority: self.org_auth.pubkey(),
                payer: self.relayer.pubkey(),
                status_list: status_pda(&self.program, list_index),
                system_program: system_program::ID,
            }
            .to_account_metas(None),
        )
    }

    fn status_op(&self, signer: &Pubkey, with_grant: bool, schema_index: u8, list: u32) -> acc::StatusListOp {
        acc::StatusListOp {
            config: config_pda(),
            org: self.org,
            program: self.program,
            schema: schema_pda(&self.program, schema_index),
            status_list: status_pda(&self.program, list),
            grant: with_grant.then(|| grant_pda(&self.program, signer)),
            signer: *signer,
        }
    }

    pub fn ix_reserve(&self, signer: &Pubkey, with_grant: bool, schema_index: u8, list_index: u32, n: u16) -> Instruction {
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::ReserveStatusBits {
                schema_index,
                list_index,
                n,
            }
            .data(),
            self.status_op(signer, with_grant, schema_index, list_index)
                .to_account_metas(None),
        )
    }

    pub fn ix_revoke_batch_entry(&self, signer: &Pubkey, with_grant: bool, schema_index: u8, list_index: u32, bit: u16) -> Instruction {
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::RevokeBatchEntry {
                schema_index,
                list_index,
                bit,
                reason: 1,
            }
            .data(),
            self.status_op(signer, with_grant, schema_index, list_index)
                .to_account_metas(None),
        )
    }

    pub fn ix_commit_batch(
        &self,
        issuer: &Pubkey,
        schema_index: u8,
        event_id: [u8; 16],
        root: [u8; 32],
        count: u32,
        status_list_index: u32,
    ) -> Instruction {
        let schema: SchemaConfig = self.fetch(&schema_pda(&self.program, schema_index));
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::CommitBatch {
                schema_index,
                event_id,
                root,
                count,
                status_list_index,
            }
            .data(),
            acc::CommitBatch {
                config: config_pda(),
                org: self.org,
                program: self.program,
                schema: schema_pda(&self.program, schema_index),
                grant: grant_pda(&self.program, issuer),
                issuer: *issuer,
                payer: self.relayer.pubkey(),
                status_list: status_pda(&self.program, status_list_index),
                batch: batch_pda(&self.program, schema_index, schema.next_batch_seq),
                system_program: system_program::ID,
            }
            .to_account_metas(None),
        )
    }

    pub fn ix_sync(&self, issuer: &Pubkey, wallet: Pubkey, new_total: u64) -> Instruction {
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::SyncPoints { wallet, new_total }.data(),
            acc::SyncPoints {
                config: config_pda(),
                org: self.org,
                program: self.program,
                grant: grant_pda(&self.program, issuer),
                issuer: *issuer,
                payer: self.relayer.pubkey(),
                member: member_pda(&self.program, &wallet),
                system_program: system_program::ID,
            }
            .to_account_metas(None),
        )
    }

    pub fn ix_redeem(&self, wallet: &Pubkey, member_of: &Pubkey, amount: u64, redemption_id: [u8; 16]) -> Instruction {
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::Redeem {
                amount,
                redemption_id,
            }
            .data(),
            acc::Redeem {
                config: config_pda(),
                org: self.org,
                program: self.program,
                member: member_pda(&self.program, member_of),
                wallet: *wallet,
            }
            .to_account_metas(None),
        )
    }

    pub fn ix_expire(&self, wallet: &Pubkey) -> Instruction {
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::ExpireMember {}.data(),
            acc::ExpireMember {
                config: config_pda(),
                org: self.org,
                program: self.program,
                member: member_pda(&self.program, wallet),
            }
            .to_account_metas(None),
        )
    }

    pub fn ix_clawback(&self, authority: &Pubkey, wallet: &Pubkey, amount: u64) -> Instruction {
        Instruction::new_with_bytes(
            oq_core::ID,
            &ix::Clawback { amount, reason: 1 }.data(),
            acc::Clawback {
                org: self.org,
                program: self.program,
                authority: *authority,
                member: member_pda(&self.program, wallet),
            }
            .to_account_metas(None),
        )
    }
}

pub fn clone(k: &Keypair) -> Keypair {
    Keypair::try_from(k.to_bytes().as_slice()).unwrap()
}
