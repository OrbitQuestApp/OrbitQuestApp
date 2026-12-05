#![no_std]
//! `oq_core`: programas (comercios y marcas), vales y raíces merkle
//! diarias de OrbitQuest.
//!
//! Misiones, visitas y progreso viven off-chain. Aquí solo se registran:
//! 1. los vales (emisión, canje y reclamo a una wallet propia),
//! 2. una raíz merkle diaria por programa con el conteo de visitas verificadas.
//!
//! Ningún evento ni dato de lectura pública identifica a la persona: `holder`
//! es `sha256(userId ‖ sal_del_programa)` y nunca se emite en eventos.

use soroban_sdk::{
    contract, contractclient, contracterror, contractevent, contractimpl, contracttype,
    panic_with_error, Address, BytesN, ContractExecutable, Env, String, Vec,
};

/// Máximo de vales por llamada a `issue_vouchers`.
pub const MAX_BATCH: u32 = 50;

const DAY_IN_LEDGERS: u32 = 17_280;
const TTL_THRESHOLD: u32 = 30 * DAY_IN_LEDGERS;
const TTL_EXTEND_TO: u32 = 120 * DAY_IN_LEDGERS;

// ---------------------------------------------------------------- tipos

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Config {
    pub admin: Address,
    pub relayer: Address,
    pub collectibles: Address,
    pub next_voucher_id: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Program {
    pub owner: Address,
    pub active: bool,
    pub name_hash: BytesN<32>,
}

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VoucherStatus {
    Active,
    Redeemed,
    Claimed,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Voucher {
    pub program: u32,
    pub campaign: BytesN<32>,
    pub holder: BytesN<32>,
    pub status: VoucherStatus,
    pub expires_at: u64,
}

/// Elemento de `issue_vouchers`.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VoucherRequest {
    pub holder: BytesN<32>,
    pub campaign: BytesN<32>,
    pub expires_at: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DailyRoot {
    pub root: BytesN<32>,
    pub count: u32,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Config,
    Program(u32),
    Operator(u32, Address),
    Voucher(u64),
    DailyRoot(u32, u32),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    NotAuthorized = 1,
    ProgramInactive = 2,
    VoucherNotFound = 3,
    VoucherNotActive = 4,
    VoucherExpired = 5,
    RootAlreadyCommitted = 6,
    BatchTooLarge = 7,
    ProgramNotFound = 8,
    ProgramAlreadyExists = 9,
    VoucherIdOverflow = 10,
    InvalidExpiry = 11,
}

// ---------------------------------------------------------------- eventos

#[contractevent]
pub struct VoucherIssued {
    #[topic]
    pub program: u32,
    pub id: u64,
    pub campaign: BytesN<32>,
}

#[contractevent]
pub struct VoucherRedeemed {
    #[topic]
    pub program: u32,
    pub id: u64,
}

#[contractevent]
pub struct VoucherClaimed {
    #[topic]
    pub program: u32,
    pub id: u64,
}

#[contractevent]
pub struct RootCommitted {
    #[topic]
    pub program: u32,
    pub day: u32,
    pub count: u32,
}

// ---------------------------------------------------------------- colección

/// Interfaz mínima de `oq_collectibles` que usa este contrato.
#[contractclient(name = "CollectiblesClient")]
pub trait Collectibles {
    fn mint(e: Env, to: Address, token_id: u32, uri: String);
}

// ---------------------------------------------------------------- contrato

#[contract]
pub struct OqCore;

fn config(e: &Env) -> Config {
    e.storage().instance().get(&DataKey::Config).unwrap()
}

fn save_config(e: &Env, cfg: &Config) {
    e.storage().instance().set(&DataKey::Config, cfg);
    e.storage().instance().extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
}

fn set_persistent<V: soroban_sdk::IntoVal<Env, soroban_sdk::Val>>(
    e: &Env,
    key: &DataKey,
    value: &V,
) {
    e.storage().persistent().set(key, value);
    e.storage()
        .persistent()
        .extend_ttl(key, TTL_THRESHOLD, TTL_EXTEND_TO);
}

fn program(e: &Env, id: u32) -> Program {
    e.storage()
        .persistent()
        .get(&DataKey::Program(id))
        .unwrap_or_else(|| panic_with_error!(e, Error::ProgramNotFound))
}

fn active_program(e: &Env, id: u32) -> Program {
    let p = program(e, id);
    if !p.active {
        panic_with_error!(e, Error::ProgramInactive);
    }
    p
}

fn voucher(e: &Env, id: u64) -> Voucher {
    e.storage()
        .persistent()
        .get(&DataKey::Voucher(id))
        .unwrap_or_else(|| panic_with_error!(e, Error::VoucherNotFound))
}

/// Un vale es usable si está `Active` y no ha vencido.
fn require_usable(e: &Env, v: &Voucher) {
    if v.status != VoucherStatus::Active {
        panic_with_error!(e, Error::VoucherNotActive);
    }
    if e.ledger().timestamp() >= v.expires_at {
        panic_with_error!(e, Error::VoucherExpired);
    }
}

#[contractimpl]
impl OqCore {
    /// Configuración inicial, en el despliegue (equivale a `init`; al ser
    /// constructor no se puede adelantar nadie a llamarlo).
    pub fn __constructor(e: &Env, admin: Address, relayer: Address, collectibles: Address) {
        save_config(
            e,
            &Config {
                admin,
                relayer,
                collectibles,
                next_voucher_id: 1,
            },
        );
    }

    // ------------------------------------------------------------ admin

    /// Rota la cuenta del relayer (p. ej. si se compromete su llave).
    pub fn set_relayer(e: &Env, relayer: Address) {
        let mut cfg = config(e);
        cfg.admin.require_auth();
        cfg.relayer = relayer;
        save_config(e, &cfg);
    }

    pub fn set_admin(e: &Env, new_admin: Address) {
        let mut cfg = config(e);
        cfg.admin.require_auth();
        new_admin.require_auth();
        cfg.admin = new_admin;
        save_config(e, &cfg);
    }

    pub fn upgrade(e: &Env, wasm_hash: BytesN<32>) {
        config(e).admin.require_auth();
        e.deployer()
            .update_current_contract(ContractExecutable::Wasm(wasm_hash));
    }

    pub fn get_config(e: &Env) -> Config {
        config(e)
    }

    // ------------------------------------------------------------ programas

    pub fn register_program(e: &Env, id: u32, owner: Address, name_hash: BytesN<32>) {
        config(e).admin.require_auth();
        let key = DataKey::Program(id);
        if e.storage().persistent().has(&key) {
            panic_with_error!(e, Error::ProgramAlreadyExists);
        }
        set_persistent(
            e,
            &key,
            &Program {
                owner,
                active: true,
                name_hash,
            },
        );
    }

    /// Pausa o reactiva un programa. `caller` debe ser el admin o el owner.
    pub fn set_program_active(e: &Env, caller: Address, id: u32, active: bool) {
        let mut p = program(e, id);
        if caller != config(e).admin && caller != p.owner {
            panic_with_error!(e, Error::NotAuthorized);
        }
        caller.require_auth();
        p.active = active;
        set_persistent(e, &DataKey::Program(id), &p);
    }

    /// Alta o baja de un cajero u operador. Solo el owner del programa.
    pub fn set_operator(e: &Env, program_id: u32, op: Address, enabled: bool) {
        program(e, program_id).owner.require_auth();
        let key = DataKey::Operator(program_id, op);
        if enabled {
            set_persistent(e, &key, &true);
        } else {
            e.storage().persistent().remove(&key);
        }
    }

    pub fn is_operator(e: &Env, program_id: u32, op: Address) -> bool {
        e.storage()
            .persistent()
            .get(&DataKey::Operator(program_id, op))
            .unwrap_or(false)
    }

    pub fn get_program(e: &Env, id: u32) -> Option<Program> {
        e.storage().persistent().get(&DataKey::Program(id))
    }

    // ------------------------------------------------------------ vales

    /// Emite un lote de vales (máx. `MAX_BATCH`). Devuelve sus ids en orden.
    pub fn issue_vouchers(e: &Env, program_id: u32, items: Vec<VoucherRequest>) -> Vec<u64> {
        let mut cfg = config(e);
        cfg.relayer.require_auth();
        if items.len() > MAX_BATCH {
            panic_with_error!(e, Error::BatchTooLarge);
        }
        active_program(e, program_id);

        let now = e.ledger().timestamp();
        let mut ids = Vec::new(e);
        for item in items.iter() {
            if item.expires_at <= now {
                panic_with_error!(e, Error::InvalidExpiry);
            }
            let id = cfg.next_voucher_id;
            // El id se reutiliza como token_id (u32) del NFT al reclamarlo.
            if id > u32::MAX as u64 {
                panic_with_error!(e, Error::VoucherIdOverflow);
            }
            cfg.next_voucher_id += 1;

            set_persistent(
                e,
                &DataKey::Voucher(id),
                &Voucher {
                    program: program_id,
                    campaign: item.campaign.clone(),
                    holder: item.holder,
                    status: VoucherStatus::Active,
                    expires_at: item.expires_at,
                },
            );
            VoucherIssued {
                program: program_id,
                id,
                campaign: item.campaign,
            }
            .publish(e);
            ids.push_back(id);
        }
        save_config(e, &cfg);
        ids
    }

    /// Canje en caja de un vale bajo custodia. Un vale `Claimed` no pasa por
    /// aquí: se canjea quemando el NFT desde la wallet del usuario.
    pub fn redeem(e: &Env, voucher_id: u64) {
        config(e).relayer.require_auth();
        let mut v = voucher(e, voucher_id);
        active_program(e, v.program);
        require_usable(e, &v);

        v.status = VoucherStatus::Redeemed;
        set_persistent(e, &DataKey::Voucher(voucher_id), &v);
        VoucherRedeemed {
            program: v.program,
            id: voucher_id,
        }
        .publish(e);
    }

    /// Saca el vale de la custodia y lo mintea como NFT en la wallet `to`.
    /// Requiere la firma del relayer y la de `to`.
    pub fn claim_to_wallet(e: &Env, voucher_id: u64, to: Address, metadata_uri: String) {
        let cfg = config(e);
        cfg.relayer.require_auth();
        to.require_auth();

        let mut v = voucher(e, voucher_id);
        active_program(e, v.program);
        require_usable(e, &v);

        v.status = VoucherStatus::Claimed;
        set_persistent(e, &DataKey::Voucher(voucher_id), &v);

        // `issue_vouchers` garantiza que el id cabe en u32.
        let token_id = voucher_id as u32;
        CollectiblesClient::new(e, &cfg.collectibles).mint(&to, &token_id, &metadata_uri);

        VoucherClaimed {
            program: v.program,
            id: voucher_id,
        }
        .publish(e);
    }

    pub fn get_voucher(e: &Env, id: u64) -> Option<Voucher> {
        e.storage().persistent().get(&DataKey::Voucher(id))
    }

    /// Extiende la TTL de los vales indicados (job mensual). Sin auth: solo
    /// mantiene vivo estado existente. Ignora ids inexistentes.
    pub fn extend_vouchers_ttl(e: &Env, ids: Vec<u64>) {
        for id in ids.iter() {
            let key = DataKey::Voucher(id);
            if e.storage().persistent().has(&key) {
                e.storage()
                    .persistent()
                    .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
            }
        }
        e.storage().instance().extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
    }

    // ------------------------------------------------------------ raíces

    /// Publica la raíz merkle de los check-ins de `day` (días desde epoch).
    /// Una sola vez por (programa, día).
    pub fn commit_root(e: &Env, program_id: u32, day: u32, root: BytesN<32>, count: u32) {
        config(e).relayer.require_auth();
        program(e, program_id);
        let key = DataKey::DailyRoot(program_id, day);
        if e.storage().persistent().has(&key) {
            panic_with_error!(e, Error::RootAlreadyCommitted);
        }
        set_persistent(e, &key, &DailyRoot { root, count });
        RootCommitted {
            program: program_id,
            day,
            count,
        }
        .publish(e);
    }

    pub fn get_root(e: &Env, program_id: u32, day: u32) -> Option<DailyRoot> {
        e.storage()
            .persistent()
            .get(&DataKey::DailyRoot(program_id, day))
    }
}

mod test;
