//! 06-tests › facts (nivel 3 con SAS real, nivel 1 con lotes merkle y status lists).
mod common;

use anchor_lang::prelude::Pubkey;
use common::*;
use oq_core::{constants::*, error::OqError, state::*};
use solana_keypair::Keypair;
use solana_signer::Signer;

fn auth(env: &Env) -> Keypair {
    clone(&env.org_auth)
}

/// Layout de la cuenta Attestation de SAS: disc 1 + nonce 32 + credential 32 + schema 32
/// + data (4+len) + signer 32 + expiry 8 + token_account 32.
fn sas_attestation_fields(env: &Env, addr: &Pubkey) -> (Vec<u8>, Pubkey, i64, usize) {
    let a = env.svm.get_account(addr).unwrap();
    assert_eq!(a.owner, SAS_PROGRAM_ID);
    let d = &a.data;
    let len = u32::from_le_bytes(d[97..101].try_into().unwrap()) as usize;
    let data = d[101..101 + len].to_vec();
    let s = 101 + len;
    let signer = Pubkey::new_from_array(d[s..s + 32].try_into().unwrap());
    let expiry = i64::from_le_bytes(d[s + 32..s + 40].try_into().unwrap());
    (data, signer, expiry, d.len())
}

// ============================================================ issue_attestation
#[test]
fn issue_attestation_ok() {
    let (mut env, issuer) = Env::full();
    let subject = Keypair::new().pubkey();
    let i = env.ix_issue_attestation(&issuer.pubkey(), 1, subject, NO_EVENT, vec![7]);
    let meta = assert_ok(env.send(&[i], &[&issuer]));
    assert_eq!(event_count(&meta), 1);

    let att = env.attestation(1, &subject, &NO_EVENT);
    let (data, signer, expiry, size) = sas_attestation_fields(&env, &att);
    assert_eq!(data, vec![7]);
    assert_eq!(signer, sas_auth_pda(&env.program)); // regla 5
    assert_eq!(expiry, 0);
    assert_eq!(size, 173 + 1); // 02-cuentas: 173 + len
    let g: IssuerGrant = env.fetch(&grant_pda(&env.program, &issuer.pubkey()));
    assert_eq!(g.facts_used_in_period, 1);
}

#[test]
fn issue_attestation_sets_expiry() {
    let (mut env, issuer) = Env::full();
    env.add_schema(3, LEVEL_ATTESTATION, 3_600, true);
    let g = Keypair::new();
    env.create_grant(&g.pubkey(), default_grant_params(0b1000));
    let subject = Keypair::new().pubkey();
    let i = env.ix_issue_attestation(&g.pubkey(), 3, subject, NO_EVENT, vec![1]);
    assert_ok(env.send(&[i], &[&g]));
    let (_, _, expiry, _) = sas_attestation_fields(&env, &env.attestation(3, &subject, &NO_EVENT));
    assert_eq!(expiry, T0 + 3_600);
    let _ = issuer;
}

#[test]
fn issue_attestation_duplicate_is_duplicate_fact() {
    let (mut env, issuer) = Env::full();
    let subject = Keypair::new().pubkey();
    let i = env.ix_issue_attestation(&issuer.pubkey(), 1, subject, NO_EVENT, vec![1]);
    assert_ok(env.send(&[i], &[&issuer]));
    let i = env.ix_issue_attestation(&issuer.pubkey(), 1, subject, NO_EVENT, vec![2]);
    assert_oq(env.send(&[i], &[&issuer]), OqError::DuplicateFact);
    // Otro event_id u otro sujeto → otro nonce, sí se puede (F9).
    let i = env.ix_issue_attestation(&issuer.pubkey(), 1, subject, [5u8; 16], vec![2]);
    assert_ok(env.send(&[i], &[&issuer]));
}

#[test]
fn issue_attestation_grant_checks() {
    let (mut env, _) = Env::full();
    let subject = Keypair::new().pubkey();

    // Schema no permitido.
    let g = Keypair::new();
    env.create_grant(&g.pubkey(), default_grant_params(0b001));
    let i = env.ix_issue_attestation(&g.pubkey(), 1, subject, NO_EVENT, vec![1]);
    assert_oq(env.send(&[i], &[&g]), OqError::SchemaNotAllowed);

    // event_id distinto al del grant.
    let g = Keypair::new();
    let mut p = default_grant_params(0b111);
    p.event_id = [9u8; 16];
    env.create_grant(&g.pubkey(), p);
    let i = env.ix_issue_attestation(&g.pubkey(), 1, subject, [8u8; 16], vec![1]);
    assert_oq(env.send(&[i], &[&g]), OqError::EventMismatch);
    let i = env.ix_issue_attestation(&g.pubkey(), 1, subject, [9u8; 16], vec![1]);
    assert_ok(env.send(&[i], &[&g]));

    // Vigencia: antes y después.
    let g = Keypair::new();
    let mut p = default_grant_params(0b111);
    p.valid_from = T0 + 100;
    p.valid_until = T0 + 200;
    env.create_grant(&g.pubkey(), p);
    let i = env.ix_issue_attestation(&g.pubkey(), 1, subject, [1u8; 16], vec![1]);
    assert_oq(env.send(&[i], &[&g]), OqError::GrantNotActive);
    env.set_time(T0 + 201);
    let i = env.ix_issue_attestation(&g.pubkey(), 1, subject, [1u8; 16], vec![1]);
    assert_oq(env.send(&[i], &[&g]), OqError::GrantNotActive);
}

#[test]
fn issue_attestation_cap_and_period_reset() {
    let (mut env, _) = Env::full();
    let g = Keypair::new();
    let mut p = default_grant_params(0b111);
    p.facts_cap_per_period = 2;
    p.period_secs = 1_000;
    env.create_grant(&g.pubkey(), p);
    for _ in 0..2 {
        let i = env.ix_issue_attestation(&g.pubkey(), 1, Keypair::new().pubkey(), NO_EVENT, vec![1]);
        assert_ok(env.send(&[i], &[&g]));
    }
    let i = env.ix_issue_attestation(&g.pubkey(), 1, Keypair::new().pubkey(), NO_EVENT, vec![1]);
    assert_oq(env.send(&[i], &[&g]), OqError::FactsCapExceeded);

    env.set_time(T0 + 1_000);
    let i = env.ix_issue_attestation(&g.pubkey(), 1, Keypair::new().pubkey(), NO_EVENT, vec![1]);
    assert_ok(env.send(&[i], &[&g]));
    let grant: IssuerGrant = env.fetch(&grant_pda(&env.program, &g.pubkey()));
    assert_eq!(grant.period_start, T0 + 1_000);
    assert_eq!(grant.facts_used_in_period, 1);
}

#[test]
fn issue_attestation_validation_order() {
    let (mut env, issuer) = Env::full();
    let subject = Keypair::new().pubkey();
    let big = vec![0u8; 257];

    // Nivel incorrecto antes que data grande.
    let i = env.ix_issue_attestation(&issuer.pubkey(), 0, subject, NO_EVENT, big.clone());
    assert_oq(env.send(&[i], &[&issuer]), OqError::WrongAnchorLevel);

    // Data grande antes que errores del grant.
    let i = env.ix_revoke_grant(&issuer.pubkey());
    assert_ok(env.send(&[i], &[&auth(&env)]));
    let i = env.ix_issue_attestation(&issuer.pubkey(), 1, subject, NO_EVENT, big);
    assert_oq(env.send(&[i], &[&issuer]), OqError::DataTooLarge);
    let i = env.ix_issue_attestation(&issuer.pubkey(), 1, subject, NO_EVENT, vec![1]);
    assert_oq(env.send(&[i], &[&issuer]), OqError::GrantRevoked);
}

#[test]
fn issue_attestation_wrong_attestation_address() {
    let (mut env, issuer) = Env::full();
    let subject = Keypair::new().pubkey();
    let mut i = env.ix_issue_attestation(&issuer.pubkey(), 1, subject, NO_EVENT, vec![1]);
    i.accounts[10].pubkey = env.attestation(1, &Keypair::new().pubkey(), &NO_EVENT);
    assert_oq(env.send(&[i], &[&issuer]), OqError::InvalidSasAccount);
}

#[test]
fn issue_attestation_schema_paused_and_pauses() {
    let (mut env, issuer) = Env::full();
    let subject = Keypair::new().pubkey();

    let i = env.ix_set_schema_paused(1, true);
    assert_ok(env.send(&[i], &[&auth(&env)]));
    let i = env.ix_issue_attestation(&issuer.pubkey(), 1, subject, NO_EVENT, vec![1]);
    assert_oq(env.send(&[i], &[&issuer]), OqError::SchemaPaused);
    let i = env.ix_set_schema_paused(1, false);
    assert_ok(env.send(&[i], &[&auth(&env)]));

    let i = env.ix_set_paused(&env.admin.pubkey(), true);
    assert_ok(env.send(&[i], &[&clone(&env.admin)]));
    let i = env.ix_issue_attestation(&issuer.pubkey(), 1, subject, NO_EVENT, vec![1]);
    assert_oq(env.send(&[i], &[&issuer]), OqError::ProgramPaused);
    let i = env.ix_set_paused(&env.admin.pubkey(), false);
    assert_ok(env.send(&[i], &[&clone(&env.admin)]));

    let i = env.ix_set_org_status(ORG_SUSPENDED);
    assert_ok(env.send(&[i], &[&clone(&env.admin)]));
    let i = env.ix_issue_attestation(&issuer.pubkey(), 1, subject, NO_EVENT, vec![1]);
    assert_oq(env.send(&[i], &[&issuer]), OqError::OrgInactive);
    let i = env.ix_set_org_status(ORG_ACTIVE);
    assert_ok(env.send(&[i], &[&clone(&env.admin)]));

    let i = env.ix_set_program_status(PROGRAM_PAUSED);
    assert_ok(env.send(&[i], &[&auth(&env)]));
    let i = env.ix_issue_attestation(&issuer.pubkey(), 1, subject, NO_EVENT, vec![1]);
    assert_oq(env.send(&[i], &[&issuer]), OqError::ProgramInactive);
}

#[test]
fn org_suspension_only_affects_that_org() {
    let (mut env, issuer) = Env::full();
    // Org B con programa y grant propios.
    let i = env.ix_create_org([7u8; 16]);
    assert_ok(env.send(&[i], &[&clone(&env.admin)]));
    let a = (env.org, env.program);
    env.org = org_pda(&[7u8; 16]);
    env.program = program_pda(&env.org, &[8u8; 16]);
    let i = env.ix_create_program([8u8; 16], default_program_params());
    assert_ok(env.send(&[i], &[&auth(&env)]));
    let gb = Keypair::new();
    env.create_grant(&gb.pubkey(), default_grant_params(0));
    let b = (env.org, env.program);

    // Suspender A.
    (env.org, env.program) = a;
    let i = env.ix_set_org_status(ORG_SUSPENDED);
    assert_ok(env.send(&[i], &[&clone(&env.admin)]));
    let i = env.ix_sync(&issuer.pubkey(), Keypair::new().pubkey(), 1);
    assert_oq(env.send(&[i], &[&issuer]), OqError::OrgInactive);

    // B sigue funcionando.
    (env.org, env.program) = b;
    let i = env.ix_sync(&gb.pubkey(), Keypair::new().pubkey(), 1);
    assert_ok(env.send(&[i], &[&gb]));
}

#[test]
fn relayer_cannot_issue_without_grant() {
    let (mut env, _) = Env::full();
    let relayer = env.relayer.pubkey();
    let i = env.ix_issue_attestation(&relayer, 1, Keypair::new().pubkey(), NO_EVENT, vec![1]);
    assert_err(env.send(&[i], &[]), ACCOUNT_NOT_INITIALIZED);
}

// ============================================================ revoke_attestation
#[test]
fn revoke_attestation_returns_rent_and_allows_reissue() {
    let (mut env, issuer) = Env::full();
    let subject = Keypair::new().pubkey();
    let i = env.ix_issue_attestation(&issuer.pubkey(), 1, subject, NO_EVENT, vec![1]);
    assert_ok(env.send(&[i], &[&issuer]));
    let att = env.attestation(1, &subject, &NO_EVENT);
    let rent = env.lamports(&att);

    // Firma el grant (can_revoke) — funciona aunque haya pausa global (D20).
    let i = env.ix_set_paused(&env.admin.pubkey(), true);
    assert_ok(env.send(&[i], &[&clone(&env.admin)]));
    let before = env.lamports(&env.relayer.pubkey());
    let i = env.ix_revoke_attestation(&issuer.pubkey(), true, 1, subject, NO_EVENT);
    let meta = assert_ok(env.send(&[i], &[&issuer]));
    assert_eq!(event_count(&meta), 1);
    assert!(!env.exists(&att));
    let after = env.lamports(&env.relayer.pubkey());
    assert_eq!(after, before + rent - meta.fee);

    let i = env.ix_set_paused(&env.admin.pubkey(), false);
    assert_ok(env.send(&[i], &[&clone(&env.admin)]));
    let i = env.ix_issue_attestation(&issuer.pubkey(), 1, subject, NO_EVENT, vec![1]);
    assert_ok(env.send(&[i], &[&issuer]));
}

#[test]
fn revoke_attestation_checks() {
    let (mut env, issuer) = Env::full();
    let subject = Keypair::new().pubkey();
    for idx in [1u8, 2] {
        let i = env.ix_issue_attestation(&issuer.pubkey(), idx, subject, NO_EVENT, vec![1]);
        assert_ok(env.send(&[i], &[&issuer]));
    }

    // Schema no revocable.
    let i = env.ix_revoke_attestation(&env.org_auth.pubkey(), false, 2, subject, NO_EVENT);
    assert_oq(env.send(&[i], &[&auth(&env)]), OqError::NotRevocable);

    // Inexistente.
    let i = env.ix_revoke_attestation(&env.org_auth.pubkey(), false, 1, Keypair::new().pubkey(), NO_EVENT);
    assert_oq(env.send(&[i], &[&auth(&env)]), OqError::FactNotFound);

    // Dirección equivocada.
    let mut i = env.ix_revoke_attestation(&env.org_auth.pubkey(), false, 1, subject, NO_EVENT);
    i.accounts[8].pubkey = env.attestation(2, &subject, &NO_EVENT);
    assert_oq(env.send(&[i], &[&auth(&env)]), OqError::InvalidSasAccount);

    // Grant sin can_revoke.
    let g = Keypair::new();
    let mut p = default_grant_params(0b111);
    p.can_revoke = false;
    env.create_grant(&g.pubkey(), p);
    let i = env.ix_revoke_attestation(&g.pubkey(), true, 1, subject, NO_EVENT);
    assert_oq(env.send(&[i], &[&g]), OqError::Unauthorized);

    // Grant sin el schema en el bitmask (D22).
    let g = Keypair::new();
    env.create_grant(&g.pubkey(), default_grant_params(0b001));
    let i = env.ix_revoke_attestation(&g.pubkey(), true, 1, subject, NO_EVENT);
    assert_oq(env.send(&[i], &[&g]), OqError::SchemaNotAllowed);

    // Grant vencido.
    env.set_time(T0 + 31 * DAY);
    let i = env.ix_revoke_attestation(&issuer.pubkey(), true, 1, subject, NO_EVENT);
    assert_oq(env.send(&[i], &[&issuer]), OqError::GrantNotActive);

    // Sin grant y sin ser org.authority.
    let stranger = Keypair::new();
    let i = env.ix_revoke_attestation(&stranger.pubkey(), false, 1, subject, NO_EVENT);
    assert_oq(env.send(&[i], &[&stranger]), OqError::Unauthorized);

    // org.authority siempre puede.
    let i = env.ix_revoke_attestation(&env.org_auth.pubkey(), false, 1, subject, NO_EVENT);
    assert_ok(env.send(&[i], &[&auth(&env)]));
}

// ============================================================ commit_batch
#[test]
fn commit_batch_flow_and_seq() {
    let (mut env, issuer) = Env::full();
    let i = env.ix_reserve(&issuer.pubkey(), true, 0, 0, 3);
    let meta = assert_ok(env.send(&[i], &[&issuer]));
    assert_eq!(event_count(&meta), 1);

    let i = env.ix_commit_batch(&issuer.pubkey(), 0, [4u8; 16], [1u8; 32], 3, 0);
    let meta = assert_ok(env.send(&[i], &[&issuer]));
    assert_eq!(event_count(&meta), 1);
    let b: BatchRoot = env.fetch(&batch_pda(&env.program, 0, 0));
    assert_eq!((b.seq, b.count, b.root, b.issuer, b.created_at), (0, 3, [1u8; 32], issuer.pubkey(), T0));

    let i = env.ix_commit_batch(&issuer.pubkey(), 0, [4u8; 16], [2u8; 32], 1, 0);
    assert_ok(env.send(&[i], &[&issuer]));
    assert_eq!(env.fetch::<BatchRoot>(&batch_pda(&env.program, 0, 1)).seq, 1);
    assert_eq!(env.fetch::<SchemaConfig>(&schema_pda(&env.program, 0)).next_batch_seq, 2);
}

#[test]
fn commit_batch_validations() {
    let (mut env, issuer) = Env::full();
    let i = env.ix_commit_batch(&issuer.pubkey(), 0, NO_EVENT, [1u8; 32], 0, 0);
    assert_oq(env.send(&[i], &[&issuer]), OqError::InvalidParams);
    let i = env.ix_commit_batch(&issuer.pubkey(), 0, NO_EVENT, [1u8; 32], 8_193, 0);
    assert_oq(env.send(&[i], &[&issuer]), OqError::BatchTooLarge);
    let i = env.ix_commit_batch(&issuer.pubkey(), 1, NO_EVENT, [1u8; 32], 1, 0);
    assert_oq(env.send(&[i], &[&issuer]), OqError::WrongAnchorLevel);
    // Status list inexistente.
    let i = env.ix_commit_batch(&issuer.pubkey(), 0, NO_EVENT, [1u8; 32], 1, 5);
    assert_err(env.send(&[i], &[&issuer]), ACCOUNT_NOT_INITIALIZED);
    // count consume el cupo completo de una vez (cupo 10).
    let i = env.ix_commit_batch(&issuer.pubkey(), 0, NO_EVENT, [1u8; 32], 11, 0);
    assert_oq(env.send(&[i], &[&issuer]), OqError::FactsCapExceeded);
    let i = env.ix_commit_batch(&issuer.pubkey(), 0, NO_EVENT, [1u8; 32], 10, 0);
    assert_ok(env.send(&[i], &[&issuer]));
    let i = env.ix_commit_batch(&issuer.pubkey(), 0, NO_EVENT, [1u8; 32], 1, 0);
    assert_oq(env.send(&[i], &[&issuer]), OqError::FactsCapExceeded);
}

// ============================================================ reserve_status_bits (D27)
#[test]
fn reserve_status_bits_checks() {
    let (mut env, issuer) = Env::full();
    let i = env.ix_reserve(&issuer.pubkey(), true, 1, 0, 1);
    assert_oq(env.send(&[i], &[&issuer]), OqError::WrongAnchorLevel);
    let i = env.ix_reserve(&issuer.pubkey(), true, 0, 0, 0);
    assert_oq(env.send(&[i], &[&issuer]), OqError::InvalidParams);
    let i = env.ix_reserve(&issuer.pubkey(), true, 0, 0, 8_193);
    assert_oq(env.send(&[i], &[&issuer]), OqError::BatchTooLarge);

    let g = Keypair::new();
    env.create_grant(&g.pubkey(), default_grant_params(0b110));
    let i = env.ix_reserve(&g.pubkey(), true, 0, 0, 1);
    assert_oq(env.send(&[i], &[&g]), OqError::SchemaNotAllowed);

    // org.authority sin grant.
    let a = auth(&env);
    let i = env.ix_reserve(&a.pubkey(), false, 0, 0, 8_000);
    assert_ok(env.send(&[i], &[&a]));
    let i = env.ix_reserve(&issuer.pubkey(), true, 0, 0, 192);
    assert_ok(env.send(&[i], &[&issuer]));
    assert_eq!(env.fetch::<StatusList>(&status_pda(&env.program, 0)).next_free, 8_192);
    let i = env.ix_reserve(&issuer.pubkey(), true, 0, 0, 1);
    assert_oq(env.send(&[i], &[&issuer]), OqError::StatusListFull);

    // Bloqueado por la pausa (D20).
    let i = env.ix_set_paused(&env.admin.pubkey(), true);
    assert_ok(env.send(&[i], &[&clone(&env.admin)]));
    let i = env.ix_reserve(&a.pubkey(), false, 0, 0, 1);
    assert_oq(env.send(&[i], &[&a]), OqError::ProgramPaused);
}

// ============================================================ revoke_batch_entry
#[test]
fn revoke_batch_entry_checks() {
    let (mut env, issuer) = Env::full();
    let i = env.ix_reserve(&issuer.pubkey(), true, 0, 0, 10);
    assert_ok(env.send(&[i], &[&issuer]));

    let i = env.ix_revoke_batch_entry(&issuer.pubkey(), true, 0, 0, 10);
    assert_oq(env.send(&[i], &[&issuer]), OqError::BitOutOfRange);
    let i = env.ix_revoke_batch_entry(&issuer.pubkey(), true, 1, 0, 1);
    assert_oq(env.send(&[i], &[&issuer]), OqError::WrongAnchorLevel);

    // Pausa global: la revocación sigue funcionando; dos veces es idempotente.
    let i = env.ix_set_paused(&env.admin.pubkey(), true);
    assert_ok(env.send(&[i], &[&clone(&env.admin)]));
    for _ in 0..2 {
        let i = env.ix_revoke_batch_entry(&issuer.pubkey(), true, 0, 0, 9);
        let meta = assert_ok(env.send(&[i], &[&issuer]));
        assert_eq!(event_count(&meta), 1);
    }
    let list: StatusList = env.fetch(&status_pda(&env.program, 0));
    assert!(list.is_set(9));
    assert!(!list.is_set(8));

    // Schema de nivel 1 no revocable.
    let i = env.ix_set_paused(&env.admin.pubkey(), false);
    assert_ok(env.send(&[i], &[&clone(&env.admin)]));
    env.add_schema(3, LEVEL_BATCH, 0, false);
    let a = auth(&env);
    let i = env.ix_revoke_batch_entry(&a.pubkey(), false, 3, 0, 1);
    assert_oq(env.send(&[i], &[&a]), OqError::NotRevocable);
}

// ============================================================ merkle (04-formatos)
mod merkle {
    use solana_sha256_hasher::hashv;

    #[allow(clippy::too_many_arguments)]
    pub fn leaf(program: &[u8; 32], schema: u8, subject: &[u8; 32], event: &[u8; 16], data_hash: &[u8; 32], issued_at: i64, list: u32, bit: u16) -> [u8; 32] {
        hashv(&[
            &[0x00],
            b"oq:leaf:v1",
            program,
            &[schema],
            subject,
            event,
            data_hash,
            &issued_at.to_le_bytes(),
            &list.to_le_bytes(),
            &bit.to_le_bytes(),
        ])
        .to_bytes()
    }

    pub fn node(a: &[u8; 32], b: &[u8; 32]) -> [u8; 32] {
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        hashv(&[&[0x01], lo, hi]).to_bytes()
    }

    /// Árbol con pares ordenados; el impar sube sin duplicarse.
    pub fn build(leaves: &[[u8; 32]]) -> (Vec<Vec<[u8; 32]>>, [u8; 32]) {
        let mut levels = vec![leaves.to_vec()];
        while levels.last().unwrap().len() > 1 {
            let cur = levels.last().unwrap();
            let next: Vec<_> = cur
                .chunks(2)
                .map(|c| if c.len() == 2 { node(&c[0], &c[1]) } else { c[0] })
                .collect();
            levels.push(next);
        }
        let root = levels.last().unwrap()[0];
        (levels, root)
    }

    pub fn proof(levels: &[Vec<[u8; 32]>], mut idx: usize) -> Vec<[u8; 32]> {
        let mut p = vec![];
        for level in &levels[..levels.len() - 1] {
            let sib = idx ^ 1;
            if sib < level.len() {
                p.push(level[sib]);
            }
            idx /= 2;
        }
        p
    }

    pub fn verify(leaf: [u8; 32], proof: &[[u8; 32]], root: [u8; 32]) -> bool {
        proof.iter().fold(leaf, |acc, s| node(&acc, s)) == root
    }
}

#[test]
fn merkle_proofs_against_on_chain_root() {
    let (mut env, issuer) = Env::full();
    let program = env.program.to_bytes();
    let data_hash = solana_sha256_hasher::hashv(&[br#"{"checkin":1764300000,"method":"nfc_sun","t":"attendance","v":1}"#]).to_bytes();
    let subjects: Vec<[u8; 32]> = (0..5).map(|_| Keypair::new().pubkey().to_bytes()).collect();
    let event = [4u8; 16];
    // Árbol impar (5 hojas).
    let leaves: Vec<_> = subjects
        .iter()
        .enumerate()
        .map(|(i, s)| merkle::leaf(&program, 0, s, &event, &data_hash, T0, 0, i as u16))
        .collect();
    let (levels, root) = merkle::build(&leaves);

    let i = env.ix_reserve(&issuer.pubkey(), true, 0, 0, 5);
    assert_ok(env.send(&[i], &[&issuer]));
    let i = env.ix_commit_batch(&issuer.pubkey(), 0, event, root, 5, 0);
    assert_ok(env.send(&[i], &[&issuer]));
    let on_chain: BatchRoot = env.fetch(&batch_pda(&env.program, 0, 0));
    assert!(T0 <= on_chain.created_at);

    // Prueba válida para todas las hojas, incluida la que sube sola.
    for (i, l) in leaves.iter().enumerate() {
        assert!(merkle::verify(*l, &merkle::proof(&levels, i), on_chain.root), "hoja {i}");
    }
    // Hoja alterada en un byte.
    let mut bad = leaves[1];
    bad[0] ^= 1;
    assert!(!merkle::verify(bad, &merkle::proof(&levels, 1), on_chain.root));
    // Hoja de otro lote.
    let other = merkle::leaf(&program, 0, &subjects[0], &[9u8; 16], &data_hash, T0, 0, 0);
    assert!(!merkle::verify(other, &merkle::proof(&levels, 0), on_chain.root));
    // Nodo interno usado como hoja: el prefijo 0x00/0x01 lo impide.
    let internal = levels[1][0];
    let fake_proof = merkle::proof(&levels[1..], 0);
    assert!(merkle::verify(internal, &fake_proof, on_chain.root)); // como nodo sí cuadra…
    let as_leaf = solana_sha256_hasher::hashv(&[&[0x00], &internal]).to_bytes();
    assert!(!merkle::verify(as_leaf, &fake_proof, on_chain.root)); // …pero no como hoja.

    // Verificación completa: bit en 0 en la StatusList.
    let list: StatusList = env.fetch(&status_pda(&env.program, 0));
    assert!(!list.is_set(3));
}
