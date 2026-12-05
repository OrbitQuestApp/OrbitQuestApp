#![cfg(test)]
extern crate std;

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env, String};

fn setup() -> (Env, OqCollectiblesClient<'static>, Address, Address) {
    let env = Env::default();
    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let id = env.register(
        OqCollectibles,
        (
            admin.clone(),
            String::from_str(&env, "OrbitQuest Vales"),
            String::from_str(&env, "OQ"),
        ),
    );
    let client = OqCollectiblesClient::new(&env, &id);
    env.mock_all_auths();
    client.set_minter(&minter);
    (env, client, admin, minter)
}

#[test]
fn mint_sets_owner_uri_and_enumeration() {
    let (env, client, _admin, _minter) = setup();
    let user = Address::generate(&env);
    let uri = String::from_str(&env, "ipfs://bafy/7.json");

    client.mint(&user, &7, &uri);

    assert_eq!(client.owner_of(&7), user);
    assert_eq!(client.balance(&user), 1);
    assert_eq!(client.total_supply(), 1);
    assert_eq!(client.get_owner_token_id(&user, &0), 7);
    assert_eq!(client.token_uri(&7), uri);
    assert_eq!(client.name(), String::from_str(&env, "OrbitQuest Vales"));
}

#[test]
fn mint_requires_minter_auth() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let id = env.register(
        OqCollectibles,
        (
            admin.clone(),
            String::from_str(&env, "OrbitQuest Vales"),
            String::from_str(&env, "OQ"),
        ),
    );
    let client = OqCollectiblesClient::new(&env, &id);
    env.mock_all_auths();
    client.set_minter(&minter);
    env.set_auths(&[]);

    let user = Address::generate(&env);
    let res = client.try_mint(&user, &1, &String::from_str(&env, "ipfs://x"));
    assert!(res.is_err());
}

#[test]
fn mint_without_minter_fails() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(
        OqCollectibles,
        (
            Address::generate(&env),
            String::from_str(&env, "OrbitQuest Vales"),
            String::from_str(&env, "OQ"),
        ),
    );
    let client = OqCollectiblesClient::new(&env, &id);
    let res = client.try_mint(
        &Address::generate(&env),
        &1,
        &String::from_str(&env, "ipfs://x"),
    );
    assert_eq!(res, Err(Ok(CollectiblesError::MinterNotSet.into())));
}

#[test]
fn burn_removes_token() {
    let (env, client, _admin, _minter) = setup();
    let user = Address::generate(&env);
    client.mint(&user, &3, &String::from_str(&env, "ipfs://x"));

    client.burn(&user, &3);

    assert_eq!(client.balance(&user), 0);
    assert_eq!(client.total_supply(), 0);
    assert!(client.try_owner_of(&3).is_err());
    assert!(client.try_token_uri(&3).is_err());
}

#[test]
fn burn_by_non_owner_fails() {
    let (env, client, _admin, _minter) = setup();
    let user = Address::generate(&env);
    let other = Address::generate(&env);
    client.mint(&user, &3, &String::from_str(&env, "ipfs://x"));

    assert!(client.try_burn(&other, &3).is_err());
}
