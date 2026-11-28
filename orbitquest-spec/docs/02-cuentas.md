# 02 — Cuentas (programa `oq_core`)

Convenciones:
- Los IDs de negocio (`org_id`, `prog_id`, `event_id`, `redemption_id`) son UUID v4 como `[u8; 16]`. `event_id = [0; 16]` significa "sin evento".
- Timestamps `i64` en segundos Unix (`Clock::unix_timestamp`).
- `status` y los enums se guardan como `u8`.
- Tamaños en bytes **incluyendo** el discriminador de 8 bytes de Anchor.
- Rent estimado = `(bytes + 128) × 6_960` lamports (rent-exempt). Lo paga siempre el relayer.
- Todas las seeds viven en `constants.rs`.

## Config — global
Seeds: `["config"]` · 42 bytes · ~0.00118 SOL

| Campo | Tipo | Nota |
|---|---|---|
| admin | Pubkey | multisig Squads de OrbitQuest |
| paused | bool | pausa global de emisión y canje |
| bump | u8 | |

## Organization
Seeds: `["org", org_id]` · 66 bytes · ~0.00135 SOL

| Campo | Tipo | Nota |
|---|---|---|
| org_id | [u8;16] | |
| authority | Pubkey | llave KMS custodiada por OrbitQuest (D13) |
| status | u8 | 0 = Active, 1 = Suspended |
| created_at | i64 | |
| bump | u8 | |

## Program
Seeds: `["prog", org, prog_id]` · 130 bytes · ~0.00180 SOL

| Campo | Tipo | Nota |
|---|---|---|
| org | Pubkey | |
| prog_id | [u8;16] | |
| kind | u8 | 0 = Loyalty, 1 = Academic, 2 = Attendance, 3 = Campaign, 4 = Custom (solo informativo) |
| sas_credential | Pubkey | credential SAS creado por CPI en `create_program`; PDA `["credential", sas_auth, SAS_CREDENTIAL_NAME]` (D23) |
| min_identity_level | u8 | 0 a 3; lo exige el backend al emitir |
| points_enabled | bool | |
| expiry_mode | u8 | 0 = None, 1 = Inactivity |
| expiry_days | u16 | usado si `expiry_mode = 1` |
| total_released | u64 | puntos sincronizados on-chain (acumulado) |
| total_redeemed | u64 | |
| total_expired | u64 | |
| total_clawed_back | u64 | |
| schema_count | u8 | máximo 64 (bitmask del grant) |
| funding | u8 | 0 = Prepaid, 1 = Sponsored (D7) |
| status | u8 | 0 = Active, 1 = Paused, 2 = Closed (terminal, D26) |
| bump | u8 | |

PDA de firma para SAS: `["sas_auth", program]`, sin datos. Es la authority y el único signer autorizado del credential SAS del programa.

## SchemaConfig
Seeds: `["schema", program, index: u8]` · 93 bytes · ~0.00154 SOL

| Campo | Tipo | Nota |
|---|---|---|
| program | Pubkey | |
| index | u8 | posición en el bitmask del grant (0..63) |
| sas_schema | Pubkey | schema SAS (solo nivel 3; `default` en nivel 1); PDA `["schema", sas_credential, "s"+index, [1]]` (D23) |
| anchor_level | u8 | 1 = Batch, 3 = Attestation |
| expiry_secs | i64 | 0 = no vence; si no, `expiry = issued_at + expiry_secs` |
| revocable | bool | |
| paused | bool | |
| next_batch_seq | u64 | solo nivel 1 |
| bump | u8 | |

## IssuerGrant
Seeds: `["grant", program, signer]` · 167 bytes · ~0.00205 SOL
Los grants **nunca se cierran**: se revocan con `revoked_at`.
**Inmutables tras crearse (D18):** `signer`, `schemas_bitmask`, `event_id`, `valid_from`, `valid_until`, `points_allowed`, `can_revoke`. Solo se pueden editar `facts_cap_per_period`, `max_points_per_sync`, `points_cap_per_period` y `period_secs`.

| Campo | Tipo | Nota |
|---|---|---|
| program | Pubkey | |
| signer | Pubkey | llave KMS del actor (D9) |
| schemas_bitmask | u64 | bit i = puede emitir con el schema i |
| facts_cap_per_period | u32 | 0 = sin hechos |
| facts_used_in_period | u32 | |
| points_allowed | bool | |
| max_points_per_sync | u64 | |
| points_cap_per_period | u64 | |
| points_used_in_period | u64 | |
| period_secs | u32 | ej. 86_400 |
| period_start | i64 | |
| valid_from | i64 | |
| valid_until | i64 | |
| event_id | [u8;16] | `[0;16]` = cualquier evento |
| can_revoke | bool | puede revocar hechos del programa |
| revoked_at | i64 | 0 = vigente |
| bump | u8 | |

Reinicio de periodo (al usar el grant): si `now >= period_start + period_secs`, entonces `period_start = now`, `facts_used_in_period = 0` y `points_used_in_period = 0`.

## BatchRoot (nivel 1)
Seeds: `["batch", program, schema_index: u8, seq: u64]` · 146 bytes · ~0.00191 SOL

| Campo | Tipo | Nota |
|---|---|---|
| program | Pubkey | |
| schema_index | u8 | |
| seq | u64 | = `SchemaConfig.next_batch_seq` al crearse |
| root | [u8;32] | formato en 04-formatos.md |
| count | u32 | hojas en el lote |
| issuer | Pubkey | signer del grant |
| event_id | [u8;16] | |
| created_at | i64 | |
| status_list_index | u32 | lista de revocación usada por el lote |
| bump | u8 | |

## StatusList (revocación de nivel 1)
Seeds: `["status", program, list_index: u32]` · 1_071 bytes · ~0.00835 SOL (8_192 entradas)

| Campo | Tipo | Nota |
|---|---|---|
| program | Pubkey | |
| list_index | u32 | |
| bits | [u8; 1024] | bit = 1 → revocado |
| next_free | u16 | siguiente bit libre a asignar (lo usa el batcher) |
| bump | u8 | |

## Member (puntos)
Seeds: `["member", program, wallet]` · 105 bytes · ~0.00162 SOL
Se crea con `init_if_needed` en el primer `sync_points` (feature `init-if-needed` de Anchor). `wallet` llega como argumento de la instrucción (D29). Anchor solo valida owner, tamaño y rent de una cuenta existente, así que el handler inicializa `program`, `wallet` y `bump` únicamente si `member.wallet == Pubkey::default()`; si no, no los toca.

| Campo | Tipo | Nota |
|---|---|---|
| program | Pubkey | |
| wallet | Pubkey | wallet HD de Privy del usuario para este programa (D5) |
| synced_total | u64 | último total acumulado sincronizado (monotónico) |
| balance | u64 | saldo canjeable on-chain |
| total_redeemed | u64 | |
| last_activity_ts | i64 | se actualiza en sync, redeem |
| bump | u8 | |

## Attestation SAS (nivel 3) — cuenta de SAS, no nuestra
Seeds (bajo `SAS_PROGRAM_ID`): `["attestation", sas_credential, sas_schema, nonce]` (D23).
Layout SAS: discriminador 1 + nonce 32 + credential 32 + schema 32 + data (4 + len) + signer 32 + expiry 8 + token_account 32 = **173 + len** bytes (sin discriminador Anchor). Con 64 bytes de datos: 237 bytes · ~0.00254 SOL.
- `nonce` = derivado (ver 04-formatos.md). Garantiza unicidad.
- SAS rechaza `expiry < now` salvo `expiry = 0`; con `expiry = now + expiry_secs` nunca ocurre.
- `expiry` = la de `SchemaConfig.expiry_secs`.
- Sin token account vinculada (no usamos tokenized attestations en el MVP).
