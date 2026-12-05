#![cfg(test)]
extern crate std;

use super::*;
use oq_collectibles::{OqCollectibles, OqCollectiblesClient};
use soroban_sdk::{
    testutils::{Address as _, Ledger, MockAuth, MockAuthInvoke},
    vec, Address, BytesN, Env, IntoVal, String, Vec,
};

const NOW: u64 = 1_000_000;
const PROGRAM: u32 = 1;

struct Setup {
    env: Env,
    core: OqCoreClient<'static>,
    nft: OqCollectiblesClient<'static>,
    core_id: Address,
    admin: Address,
    relayer: Address,
    owner: Address,
}

fn setup() -> Setup {
    let env = Env::default();
    env.ledger().set_timestamp(NOW);
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let relayer = Address::generate(&env);
    let owner = Address::generate(&env);

    let nft_id = env.register(
        OqCollectibles,
        (
            admin.clone(),
            String::from_str(&env, "OrbitQuest Vales"),
            String::from_str(&env, "OQ"),
        ),
    );
    let core_id = env.register(OqCore, (admin.clone(), relayer.clone(), nft_id.clone()));
    let nft = OqCollectiblesClient::new(&env, &nft_id);
    nft.set_minter(&core_id);

    let core = OqCoreClient::new(&env, &core_id);
    core.register_program(&PROGRAM, &owner, &BytesN::from_array(&env, &[9; 32]));

    Setup {
        env,
        core,
        nft,
        core_id,
        admin,
        relayer,
        owner,
    }
}

fn req(env: &Env, n: u8, expires_at: u64) -> VoucherRequest {
    VoucherRequest {
        holder: BytesN::from_array(env, &[n; 32]),
        campaign: BytesN::from_array(env, &[7; 32]),
        expires_at,
    }
}

fn issue_one(s: &Setup) -> u64 {
    let ids = s
        .core
        .issue_vouchers(&PROGRAM, &vec![&s.env, req(&s.env, 1, NOW + 3600)]);
    ids.get(0).unwrap()
}

fn err(e: Error) -> Result<soroban_sdk::Error, soroban_sdk::InvokeError> {
    Ok(e.into())
}

// ---------------------------------------------------------------- flujo feliz

#[test]
fn happy_path_register_issue_redeem() {
    let s = setup();
    let ids = s.core.issue_vouchers(
        &PROGRAM,
        &vec![&s.env, req(&s.env, 1, NOW + 60), req(&s.env, 2, NOW + 60)],
    );
    assert_eq!(ids, vec![&s.env, 1u64, 2u64]);

    let v = s.core.get_voucher(&1).unwrap();
    assert_eq!(v.status, VoucherStatus::Active);
    assert_eq!(v.program, PROGRAM);
    assert_eq!(v.holder, BytesN::from_array(&s.env, &[1; 32]));

    s.core.redeem(&1);
    assert_eq!(s.core.get_voucher(&1).unwrap().status, VoucherStatus::Redeemed);
    assert_eq!(s.core.get_voucher(&2).unwrap().status, VoucherStatus::Active);
    assert_eq!(s.core.get_config().next_voucher_id, 3);
}

#[test]
fn issue_and_redeem_require_relayer_auth() {
    let s = setup();
    let id = issue_one(&s);
    assert_eq!(
        s.env.auths()[0].0,
        s.relayer,
        "issue_vouchers debe exigir la firma del relayer"
    );

    s.core.redeem(&id);
    assert_eq!(s.env.auths()[0].0, s.relayer);
}

// ---------------------------------------------------------------- canje

#[test]
fn cannot_redeem_twice() {
    let s = setup();
    let id = issue_one(&s);
    s.core.redeem(&id);
    assert_eq!(s.core.try_redeem(&id), Err(err(Error::VoucherNotActive)));
}

#[test]
fn cannot_redeem_expired() {
    let s = setup();
    let id = issue_one(&s);
    s.env.ledger().set_timestamp(NOW + 3600);
    assert_eq!(s.core.try_redeem(&id), Err(err(Error::VoucherExpired)));
}

#[test]
fn cannot_redeem_without_relayer_auth() {
    let s = setup();
    let id = issue_one(&s);
    s.env.set_auths(&[]);
    assert!(s.core.try_redeem(&id).is_err());
    assert_eq!(s.core.get_voucher(&id).unwrap().status, VoucherStatus::Active);
}

#[test]
fn redeem_unknown_voucher_fails() {
    let s = setup();
    assert_eq!(s.core.try_redeem(&42), Err(err(Error::VoucherNotFound)));
}

#[test]
fn paused_program_blocks_issue_and_redeem() {
    let s = setup();
    let id = issue_one(&s);
    s.core.set_program_active(&s.owner, &PROGRAM, &false);

    assert_eq!(s.core.try_redeem(&id), Err(err(Error::ProgramInactive)));
    assert_eq!(
        s.core
            .try_issue_vouchers(&PROGRAM, &vec![&s.env, req(&s.env, 1, NOW + 60)]),
        Err(err(Error::ProgramInactive))
    );

    s.core.set_program_active(&s.admin, &PROGRAM, &true);
    s.core.redeem(&id);
}

#[test]
fn stranger_cannot_pause_program() {
    let s = setup();
    let stranger = Address::generate(&s.env);
    assert_eq!(
        s.core.try_set_program_active(&stranger, &PROGRAM, &false),
        Err(err(Error::NotAuthorized))
    );
}

// ---------------------------------------------------------------- lotes

#[test]
fn batch_over_limit_fails() {
    let s = setup();
    let mut items = Vec::new(&s.env);
    for i in 0..=MAX_BATCH {
        items.push_back(req(&s.env, i as u8, NOW + 60));
    }
    assert_eq!(
        s.core.try_issue_vouchers(&PROGRAM, &items),
        Err(err(Error::BatchTooLarge))
    );
}

#[test]
fn batch_at_limit_succeeds() {
    let s = setup();
    let mut items = Vec::new(&s.env);
    for i in 0..MAX_BATCH {
        items.push_back(req(&s.env, i as u8, NOW + 60));
    }
    assert_eq!(s.core.issue_vouchers(&PROGRAM, &items).len(), MAX_BATCH);
}

#[test]
fn issue_already_expired_fails() {
    let s = setup();
    assert_eq!(
        s.core
            .try_issue_vouchers(&PROGRAM, &vec![&s.env, req(&s.env, 1, NOW)]),
        Err(err(Error::InvalidExpiry))
    );
}

#[test]
fn issue_to_unknown_program_fails() {
    let s = setup();
    assert_eq!(
        s.core
            .try_issue_vouchers(&99, &vec![&s.env, req(&s.env, 1, NOW + 60)]),
        Err(err(Error::ProgramNotFound))
    );
}

// ---------------------------------------------------------------- claim

#[test]
fn claim_without_holder_signature_fails() {
    let s = setup();
    let id = issue_one(&s);
    let to = Address::generate(&s.env);
    let uri = String::from_str(&s.env, "ipfs://bafy/1.json");

    // Solo firma el relayer; falta la firma de `to`.
    s.env.mock_auths(&[MockAuth {
        address: &s.relayer,
        invoke: &MockAuthInvoke {
            contract: &s.core_id,
            fn_name: "claim_to_wallet",
            args: (id, to.clone(), uri.clone()).into_val(&s.env),
            sub_invokes: &[],
        },
    }]);
    assert!(s.core.try_claim_to_wallet(&id, &to, &uri).is_err());
    assert_eq!(s.core.get_voucher(&id).unwrap().status, VoucherStatus::Active);
}

#[test]
fn claim_with_signatures_mints_nft() {
    let s = setup();
    let id = issue_one(&s);
    let to = Address::generate(&s.env);
    let uri = String::from_str(&s.env, "ipfs://bafy/1.json");

    s.core.claim_to_wallet(&id, &to, &uri);

    let signers: std::vec::Vec<Address> = s.env.auths().iter().map(|a| a.0.clone()).collect();
    assert!(signers.contains(&s.relayer));
    assert!(signers.contains(&to));

    assert_eq!(s.core.get_voucher(&id).unwrap().status, VoucherStatus::Claimed);
    assert_eq!(s.nft.owner_of(&(id as u32)), to);
    assert_eq!(s.nft.token_uri(&(id as u32)), uri);
}

#[test]
fn claimed_voucher_cannot_be_redeemed_nor_reclaimed() {
    let s = setup();
    let id = issue_one(&s);
    let to = Address::generate(&s.env);
    let uri = String::from_str(&s.env, "ipfs://x");
    s.core.claim_to_wallet(&id, &to, &uri);

    assert_eq!(s.core.try_redeem(&id), Err(err(Error::VoucherNotActive)));
    assert_eq!(
        s.core.try_claim_to_wallet(&id, &to, &uri),
        Err(err(Error::VoucherNotActive))
    );

    // El canje de un vale reclamado es quemando el NFT desde la wallet.
    s.nft.burn(&to, &(id as u32));
    assert_eq!(s.nft.balance(&to), 0);
}

#[test]
fn cannot_claim_expired_or_redeemed() {
    let s = setup();
    let a = issue_one(&s);
    let b = issue_one(&s);
    let to = Address::generate(&s.env);
    let uri = String::from_str(&s.env, "ipfs://x");

    s.core.redeem(&a);
    assert_eq!(
        s.core.try_claim_to_wallet(&a, &to, &uri),
        Err(err(Error::VoucherNotActive))
    );

    s.env.ledger().set_timestamp(NOW + 3600);
    assert_eq!(
        s.core.try_claim_to_wallet(&b, &to, &uri),
        Err(err(Error::VoucherExpired))
    );
}

#[test]
fn nobody_but_core_can_mint() {
    let s = setup();
    s.env.set_auths(&[]);
    let to = Address::generate(&s.env);
    assert!(s
        .nft
        .try_mint(&to, &1, &String::from_str(&s.env, "ipfs://x"))
        .is_err());
}

// ---------------------------------------------------------------- raíces

#[test]
fn commit_root_once_per_day() {
    let s = setup();
    let root = BytesN::from_array(&s.env, &[5; 32]);
    s.core.commit_root(&PROGRAM, &20_000, &root, &12);

    assert_eq!(
        s.core.get_root(&PROGRAM, &20_000),
        Some(DailyRoot {
            root: root.clone(),
            count: 12
        })
    );
    assert_eq!(
        s.core.try_commit_root(&PROGRAM, &20_000, &root, &13),
        Err(err(Error::RootAlreadyCommitted))
    );
    // Otro día sí se puede.
    s.core.commit_root(&PROGRAM, &20_001, &root, &3);
}

#[test]
fn commit_root_requires_relayer() {
    let s = setup();
    s.env.set_auths(&[]);
    assert!(s
        .core
        .try_commit_root(&PROGRAM, &1, &BytesN::from_array(&s.env, &[0; 32]), &0)
        .is_err());
}

// ---------------------------------------------------------------- admin

#[test]
fn duplicate_program_fails() {
    let s = setup();
    assert_eq!(
        s.core
            .try_register_program(&PROGRAM, &s.owner, &BytesN::from_array(&s.env, &[0; 32])),
        Err(err(Error::ProgramAlreadyExists))
    );
}

#[test]
fn operators_managed_by_owner() {
    let s = setup();
    let cashier = Address::generate(&s.env);
    s.core.set_operator(&PROGRAM, &cashier, &true);
    assert_eq!(s.env.auths()[0].0, s.owner);
    assert!(s.core.is_operator(&PROGRAM, &cashier));

    s.core.set_operator(&PROGRAM, &cashier, &false);
    assert!(!s.core.is_operator(&PROGRAM, &cashier));
}

#[test]
fn relayer_rotation() {
    let s = setup();
    let new_relayer = Address::generate(&s.env);
    s.core.set_relayer(&new_relayer);
    assert_eq!(s.env.auths()[0].0, s.admin);

    issue_one(&s);
    assert_eq!(s.env.auths()[0].0, new_relayer);
}
