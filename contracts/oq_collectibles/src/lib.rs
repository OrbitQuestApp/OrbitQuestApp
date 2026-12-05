#![no_std]
//! `oq_collectibles`: vales de OrbitQuest reclamados a una wallet propia, como
//! NFTs SEP-50.
//!
//! Basado en OpenZeppelin Stellar Contracts (`NonFungible` + `Enumerable` +
//! `Burnable`). Solo el `minter` (el contrato `oq_core`) puede mintear, y
//! cada token usa como id el mismo id del vale en `oq_core`. Cada token
//! guarda su propia `token_uri` (metadatos JSON genéricos en IPFS).

use soroban_sdk::ContractExecutable;
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, panic_with_error, Address, BytesN, Env,
    String,
};
use stellar_tokens::non_fungible::{
    burnable::{Burnable, NonFungibleBurnable},
    enumerable::{Enumerable, NonFungibleEnumerable},
    Base, Compose, ContractOverrides, NonFungibleToken,
};

const DAY_IN_LEDGERS: u32 = 17_280;
const TTL_THRESHOLD: u32 = 30 * DAY_IN_LEDGERS;
const TTL_EXTEND_TO: u32 = 120 * DAY_IN_LEDGERS;

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    Minter,
    TokenUri(u32),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum CollectiblesError {
    MinterNotSet = 1,
}

#[contract]
pub struct OqCollectibles;

impl OqCollectibles {
    fn admin(e: &Env) -> Address {
        e.storage().instance().get(&DataKey::Admin).unwrap()
    }

    fn bump_instance(e: &Env) {
        e.storage().instance().extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
    }
}

#[contractimpl]
impl OqCollectibles {
    /// `minter` queda sin definir: se fija con `set_minter` una vez desplegado
    /// `oq_core`, que a su vez recibe la dirección de este contrato.
    pub fn __constructor(e: &Env, admin: Address, name: String, symbol: String) {
        e.storage().instance().set(&DataKey::Admin, &admin);
        // La URI base no se usa: cada token guarda su propia `token_uri`.
        Base::set_metadata(e, String::from_str(e, ""), name, symbol);
    }

    /// Fija o rota el único contrato autorizado a mintear (`oq_core`).
    pub fn set_minter(e: &Env, minter: Address) {
        Self::admin(e).require_auth();
        e.storage().instance().set(&DataKey::Minter, &minter);
        Self::bump_instance(e);
    }

    pub fn minter(e: &Env) -> Option<Address> {
        e.storage().instance().get(&DataKey::Minter)
    }

    pub fn set_admin(e: &Env, new_admin: Address) {
        Self::admin(e).require_auth();
        new_admin.require_auth();
        e.storage().instance().set(&DataKey::Admin, &new_admin);
    }

    pub fn admin_address(e: &Env) -> Address {
        Self::admin(e)
    }

    /// Mintea `token_id` a `to` con su `uri` de metadatos. Solo el minter.
    pub fn mint(e: &Env, to: Address, token_id: u32, uri: String) {
        let minter: Address = e
            .storage()
            .instance()
            .get(&DataKey::Minter)
            .unwrap_or_else(|| panic_with_error!(e, CollectiblesError::MinterNotSet));
        minter.require_auth();

        Enumerable::mint_with_id(e, &to, token_id);

        let key = DataKey::TokenUri(token_id);
        e.storage().persistent().set(&key, &uri);
        e.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
        Self::bump_instance(e);
    }

    pub fn upgrade(e: &Env, wasm_hash: BytesN<32>) {
        Self::admin(e).require_auth();
        e.deployer()
            .update_current_contract(ContractExecutable::Wasm(wasm_hash));
    }
}

#[contractimpl(contracttrait)]
impl NonFungibleToken for OqCollectibles {
    type ContractType = Compose<(Enumerable, Burnable)>;

    fn token_uri(e: &Env, token_id: u32) -> String {
        // Falla con `NonExistentToken` si el token no existe o fue quemado.
        Self::ContractType::owner_of(e, token_id);
        e.storage()
            .persistent()
            .get(&DataKey::TokenUri(token_id))
            .unwrap_or_else(|| String::from_str(e, ""))
    }
}

#[contractimpl(contracttrait)]
impl NonFungibleEnumerable for OqCollectibles {}

#[contractimpl(contracttrait)]
impl NonFungibleBurnable for OqCollectibles {
    fn burn(e: &Env, from: Address, token_id: u32) {
        Enumerable::burn(e, &from, token_id);
        e.storage().persistent().remove(&DataKey::TokenUri(token_id));
    }

    fn burn_from(e: &Env, spender: Address, from: Address, token_id: u32) {
        Enumerable::burn_from(e, &spender, &from, token_id);
        e.storage().persistent().remove(&DataKey::TokenUri(token_id));
    }
}

mod test;
