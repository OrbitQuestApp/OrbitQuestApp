//! 06-tests › points + invariantes (fuzz determinista).
mod common;

use common::*;
use oq_core::{constants::*, error::OqError, state::*};
use solana_keypair::Keypair;
use solana_signer::Signer;

fn member(env: &Env, wallet: &Keypair) -> Member {
    env.fetch(&member_pda(&env.program, &wallet.pubkey()))
}

fn points_env() -> (Env, Keypair) {
    let mut env = Env::new();
    let g = Keypair::new();
    env.create_grant(&g.pubkey(), default_grant_params(0));
    (env, g)
}

// ============================================================ sync_points
#[test]
fn sync_creates_member_first_time() {
    let (mut env, g) = points_env();
    let w = Keypair::new();
    let before = env.lamports(&env.relayer.pubkey());
    let i = env.ix_sync(&g.pubkey(), w.pubkey(), 100);
    let meta = assert_ok(env.send(&[i], &[&g]));
    assert_eq!(event_count(&meta), 1);
    let m = member(&env, &w);
    assert_eq!((m.program, m.wallet, m.synced_total, m.balance, m.last_activity_ts), (env.program, w.pubkey(), 100, 100, T0));
    // Rent del Member lo paga el relayer (D8).
    let rent = env.lamports(&member_pda(&env.program, &w.pubkey()));
    assert_eq!(env.lamports(&env.relayer.pubkey()), before - rent - meta.fee);
    let p: ProgramState = env.fetch(&env.program);
    assert_eq!(p.total_released, 100);
}

#[test]
fn sync_monotonic_and_delta_zero() {
    let (mut env, g) = points_env();
    let w = Keypair::new();
    let i = env.ix_sync(&g.pubkey(), w.pubkey(), 100);
    assert_ok(env.send(&[i], &[&g]));
    let i = env.ix_sync(&g.pubkey(), w.pubkey(), 99);
    assert_oq(env.send(&[i], &[&g]), OqError::NonMonotonicTotal);

    env.set_time(T0 + 500);
    let i = env.ix_sync(&g.pubkey(), w.pubkey(), 100);
    assert_ok(env.send(&[i], &[&g]));
    let m = member(&env, &w);
    assert_eq!((m.balance, m.synced_total, m.last_activity_ts), (100, 100, T0 + 500));
    assert_eq!(env.fetch::<ProgramState>(&env.program).total_released, 100);
}

#[test]
fn sync_limits() {
    let (mut env, g) = points_env();
    let w = Keypair::new();
    // max_points_per_sync = 1000.
    let i = env.ix_sync(&g.pubkey(), w.pubkey(), 1_001);
    assert_oq(env.send(&[i], &[&g]), OqError::SyncTooLarge);
    // points_cap_per_period = 5000.
    for t in [1_000u64, 2_000, 3_000, 4_000, 5_000] {
        let i = env.ix_sync(&g.pubkey(), w.pubkey(), t);
        assert_ok(env.send(&[i], &[&g]));
    }
    let i = env.ix_sync(&g.pubkey(), w.pubkey(), 5_001);
    assert_oq(env.send(&[i], &[&g]), OqError::PointsCapExceeded);
    // Nuevo periodo.
    env.set_time(T0 + DAY);
    let i = env.ix_sync(&g.pubkey(), w.pubkey(), 5_001);
    assert_ok(env.send(&[i], &[&g]));
}

#[test]
fn sync_requires_points_enabled_and_allowed() {
    let mut env = Env::with_params(ProgramParams {
        points_enabled: false,
        ..default_program_params()
    });
    let g = Keypair::new();
    env.create_grant(&g.pubkey(), default_grant_params(0));
    let i = env.ix_sync(&g.pubkey(), Keypair::new().pubkey(), 1);
    assert_oq(env.send(&[i], &[&g]), OqError::PointsDisabled);

    let (mut env, _) = points_env();
    let g = Keypair::new();
    let mut p = default_grant_params(0);
    p.points_allowed = false;
    env.create_grant(&g.pubkey(), p);
    let i = env.ix_sync(&g.pubkey(), Keypair::new().pubkey(), 1);
    assert_oq(env.send(&[i], &[&g]), OqError::PointsNotAllowed);
}

#[test]
fn sync_existing_member_keeps_identity() {
    let (mut env, g) = points_env();
    let w1 = Keypair::new();
    let w2 = Keypair::new();
    let i = env.ix_sync(&g.pubkey(), w1.pubkey(), 10);
    assert_ok(env.send(&[i], &[&g]));
    let i = env.ix_sync(&g.pubkey(), w1.pubkey(), 20);
    assert_ok(env.send(&[i], &[&g]));
    let m = member(&env, &w1);
    assert_eq!((m.wallet, m.program, m.balance), (w1.pubkey(), env.program, 20));

    // Otra wallet en el argumento → otra PDA.
    let i = env.ix_sync(&g.pubkey(), w2.pubkey(), 5);
    assert_ok(env.send(&[i], &[&g]));
    assert_eq!(member(&env, &w2).balance, 5);
    assert_eq!(member(&env, &w1).balance, 20);

    // Member de w1 con la wallet w2 en el argumento → seeds no cuadran.
    let mut i = env.ix_sync(&g.pubkey(), w2.pubkey(), 6);
    i.accounts[6].pubkey = member_pda(&env.program, &w1.pubkey());
    assert_err(env.send(&[i], &[&g]), CONSTRAINT_SEEDS);
}

#[test]
fn sync_blocked_by_pause() {
    let (mut env, g) = points_env();
    let i = env.ix_set_paused(&env.admin.pubkey(), true);
    assert_ok(env.send(&[i], &[&clone(&env.admin)]));
    let i = env.ix_sync(&g.pubkey(), Keypair::new().pubkey(), 1);
    assert_oq(env.send(&[i], &[&g]), OqError::ProgramPaused);
}

// ============================================================ redeem
#[test]
fn sync_and_redeem_in_same_tx() {
    let (mut env, g) = points_env();
    let w = Keypair::new();
    let s = env.ix_sync(&g.pubkey(), w.pubkey(), 300);
    let r = env.ix_redeem(&w.pubkey(), &w.pubkey(), 120, [1u8; 16]);
    let meta = assert_ok(env.send(&[s, r], &[&g, &w]));
    assert_eq!(event_count(&meta), 2); // un evento por instrucción
    assert_eq!(meta.fee, 15_000); // 06-tests: 3 firmas
    let m = member(&env, &w);
    assert_eq!((m.balance, m.total_redeemed, m.synced_total), (180, 120, 300));
    assert_eq!(env.fetch::<ProgramState>(&env.program).total_redeemed, 120);

    // redemption_id repetido no se bloquea on-chain (dedupe off-chain).
    let r = env.ix_redeem(&w.pubkey(), &w.pubkey(), 10, [1u8; 16]);
    assert_ok(env.send(&[r], &[&w]));
}

#[test]
fn redeem_checks() {
    let (mut env, g) = points_env();
    let w = Keypair::new();
    let i = env.ix_sync(&g.pubkey(), w.pubkey(), 50);
    assert_ok(env.send(&[i], &[&g]));

    let i = env.ix_redeem(&w.pubkey(), &w.pubkey(), 0, [0u8; 16]);
    assert_oq(env.send(&[i], &[&w]), OqError::InvalidParams);
    let i = env.ix_redeem(&w.pubkey(), &w.pubkey(), 51, [0u8; 16]);
    assert_oq(env.send(&[i], &[&w]), OqError::InsufficientBalance);

    // Firma de otra wallet.
    let other = Keypair::new();
    let i = env.ix_redeem(&other.pubkey(), &w.pubkey(), 1, [0u8; 16]);
    assert_err(env.send(&[i], &[&other]), CONSTRAINT_SEEDS);

    // Pausa.
    let i = env.ix_set_paused(&env.admin.pubkey(), true);
    assert_ok(env.send(&[i], &[&clone(&env.admin)]));
    let i = env.ix_redeem(&w.pubkey(), &w.pubkey(), 1, [0u8; 16]);
    assert_oq(env.send(&[i], &[&w]), OqError::ProgramPaused);
}

// ============================================================ expire_member
#[test]
fn expire_member_rules() {
    let (mut env, g) = points_env(); // Inactivity, 30 días
    let w = Keypair::new();
    let i = env.ix_sync(&g.pubkey(), w.pubkey(), 200);
    assert_ok(env.send(&[i], &[&g]));

    let i = env.ix_expire(&w.pubkey());
    assert_oq(env.send(&[i], &[]), OqError::NotExpired);
    // Justo en el límite (==) no vence.
    env.set_time(T0 + 30 * DAY);
    let i = env.ix_expire(&w.pubkey());
    assert_oq(env.send(&[i], &[]), OqError::NotExpired);

    env.set_time(T0 + 30 * DAY + 1);
    let i = env.ix_expire(&w.pubkey());
    let meta = assert_ok(env.send(&[i], &[]));
    assert_eq!(event_count(&meta), 1);
    assert_eq!(meta.fee, 5_000); // 1 firma
    let m = member(&env, &w);
    assert_eq!((m.balance, m.synced_total), (0, 200)); // regla 7
    assert_eq!(env.fetch::<ProgramState>(&env.program).total_expired, 200);

    let i = env.ix_expire(&w.pubkey());
    assert_oq(env.send(&[i], &[]), OqError::NothingToExpire);

    // Después de vencer, sync suma solo lo nuevo (el grant de prueba vence a los 30 días).
    let g2 = Keypair::new();
    let mut p = default_grant_params(0);
    p.valid_until = T0 + 365 * DAY;
    env.create_grant(&g2.pubkey(), p);
    let i = env.ix_sync(&g2.pubkey(), w.pubkey(), 250);
    assert_ok(env.send(&[i], &[&g2]));
    assert_eq!(member(&env, &w).balance, 50);
}

#[test]
fn expire_member_disabled_and_paused() {
    let mut env = Env::with_params(ProgramParams {
        expiry_mode: EXPIRY_NONE,
        expiry_days: 0,
        ..default_program_params()
    });
    let g = Keypair::new();
    env.create_grant(&g.pubkey(), default_grant_params(0));
    let w = Keypair::new();
    let i = env.ix_sync(&g.pubkey(), w.pubkey(), 10);
    assert_ok(env.send(&[i], &[&g]));
    env.set_time(T0 + 400 * DAY);
    let i = env.ix_expire(&w.pubkey());
    assert_oq(env.send(&[i], &[]), OqError::ExpiryDisabled);

    let i = env.ix_set_paused(&env.admin.pubkey(), true);
    assert_ok(env.send(&[i], &[&clone(&env.admin)]));
    let i = env.ix_expire(&w.pubkey());
    assert_oq(env.send(&[i], &[]), OqError::ProgramPaused);
}

// ============================================================ clawback
#[test]
fn clawback_rules() {
    let (mut env, g) = points_env();
    let w = Keypair::new();
    let i = env.ix_sync(&g.pubkey(), w.pubkey(), 100);
    assert_ok(env.send(&[i], &[&g]));
    let auth = clone(&env.org_auth);

    let i = env.ix_clawback(&g.pubkey(), &w.pubkey(), 10);
    assert_oq(env.send(&[i], &[&g]), OqError::Unauthorized);
    let i = env.ix_clawback(&auth.pubkey(), &w.pubkey(), 0);
    assert_oq(env.send(&[i], &[&auth]), OqError::InvalidParams);
    let i = env.ix_clawback(&auth.pubkey(), &w.pubkey(), 101);
    assert_oq(env.send(&[i], &[&auth]), OqError::InsufficientBalance);

    // Funciona con pausa global (D20).
    let i = env.ix_set_paused(&env.admin.pubkey(), true);
    assert_ok(env.send(&[i], &[&clone(&env.admin)]));
    let i = env.ix_clawback(&auth.pubkey(), &w.pubkey(), 100);
    assert_ok(env.send(&[i], &[&auth]));
    assert_eq!(member(&env, &w).balance, 0);
    assert_eq!(env.fetch::<ProgramState>(&env.program).total_clawed_back, 100);
}

// ============================================================ invariantes (fuzz)
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

#[test]
fn invariants_hold_under_random_ops() {
    for seed in [1u64, 7, 42, 1337] {
        let mut env = Env::new();
        let g = Keypair::new();
        let mut p = default_grant_params(0);
        p.valid_until = T0 + 10_000 * DAY;
        p.points_cap_per_period = u64::MAX / 4;
        env.create_grant(&g.pubkey(), p);
        let auth = clone(&env.org_auth);
        let wallets: Vec<Keypair> = (0..4).map(|_| Keypair::new()).collect();
        let mut rng = Rng(seed);
        let mut now = T0;

        for _ in 0..120 {
            let w = &wallets[rng.below(4) as usize];
            let pda = member_pda(&env.program, &w.pubkey());
            let synced = if env.exists(&pda) { env.fetch::<Member>(&pda).synced_total } else { 0 };
            let balance = if env.exists(&pda) { env.fetch::<Member>(&pda).balance } else { 0 };
            match rng.below(5) {
                0 | 1 => {
                    let i = env.ix_sync(&g.pubkey(), w.pubkey(), synced + rng.below(1_001));
                    assert_ok(env.send(&[i], &[&g]));
                }
                2 if balance > 0 => {
                    let i = env.ix_redeem(&w.pubkey(), &w.pubkey(), 1 + rng.below(balance), [0u8; 16]);
                    assert_ok(env.send(&[i], &[w]));
                }
                3 if balance > 0 => {
                    let i = env.ix_clawback(&auth.pubkey(), &w.pubkey(), 1 + rng.below(balance));
                    assert_ok(env.send(&[i], &[&auth]));
                }
                4 => {
                    now += rng.below(40) as i64 * DAY;
                    env.set_time(now);
                    if env.exists(&pda) {
                        let _ = env.send(&[env.ix_expire(&w.pubkey())], &[]);
                    }
                }
                _ => {}
            }

            let p: ProgramState = env.fetch(&env.program);
            let (mut sum_synced, mut sum_balance) = (0u128, 0u128);
            for w in &wallets {
                let pda = member_pda(&env.program, &w.pubkey());
                if env.exists(&pda) {
                    let m: Member = env.fetch(&pda);
                    sum_synced += m.synced_total as u128;
                    sum_balance += m.balance as u128;
                }
            }
            assert_eq!(p.total_released as u128, sum_synced, "seed {seed}");
            assert_eq!(
                sum_balance,
                p.total_released as u128 - p.total_redeemed as u128 - p.total_expired as u128 - p.total_clawed_back as u128,
                "seed {seed}"
            );
        }
    }
}
