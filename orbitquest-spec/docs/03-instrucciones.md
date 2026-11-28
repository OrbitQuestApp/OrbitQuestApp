# 03 — Instrucciones (programa `oq_core`)

Reglas comunes a todas las instrucciones:
- `payer` = relayer de OrbitQuest (Signer, mut). Paga fees y rent (D8).
- **Pausa (D20, D21):** si `config.paused` (→ `ProgramPaused`), `org.status != Active` (→ `OrgInactive`) o `program.status != Active` (→ `ProgramInactive`), fallan `issue_attestation`, `commit_batch`, `reserve_status_bits`, `sync_points`, `redeem` y `expire_member`. Siguen funcionando las revocaciones, `clawback`, `revoke_grant` y las instrucciones de admin y configuración.
- **Programa cerrado (D26):** si `program.status == Closed`, también fallan `update_program`, `set_program_status`, `add_schema`, `set_schema_paused`, `create_grant`, `update_grant` y `create_status_list` (→ `ProgramInactive`).
- **Dónde va cada validación (D24):** signer, seeds, `address` y owner van en constraints y fallan antes con errores de Anchor (`ConstraintSigner`, `ConstraintSeeds`, `ConstraintAddress`, `ConstraintOwner`). Todo lo que esta spec lista como "Valida" va en el handler con `require!`, en ese orden, **después** de los chequeos de pausa y status. Relaciones entre cuentas con `address = parent.field`, no `has_one`.
- **Cuentas SAS:** las direcciones se derivan según D23. `sas_credential` y `sas_schema` se validan con `address = program.sas_credential` / `address = schema.sas_schema` y `owner = SAS_PROGRAM_ID`. Para la attestation, el handler deriva la PDA y si no coincide → `InvalidSasAccount`. Antes de crear, la cuenta destino debe estar vacía (`lamports == 0 && data_is_empty()`). Una CPI fallida aborta toda la transacción y no se puede capturar.
- **Nunca** se invocan `ChangeSchemaStatus`, `ChangeAuthorizedSigners` ni `ChangeSchemaVersion` de SAS (D25).
- Toda mutación emite un evento (`emit!`). Lista de eventos y errores al final.

---

## Módulo registry

### `init_config(admin)`
- **Firma:** deployer (upgrade authority).
- **Efecto:** crea `Config`. Solo una vez. **Evento:** `ConfigInitialized { admin }`.

### `set_paused(paused)` · `set_admin(new_admin)`
- **Firma:** `config.admin`. **Eventos:** `PausedSet { paused }`, `AdminChanged { old, new }`.

### `create_org(org_id, authority)`
- **Firma:** `config.admin`, payer.
- **Crea:** `Organization`. **Evento:** `OrgCreated`.

### `set_org_status(status)` · `set_org_authority(new)`
- **Firma:** `config.admin` (status); `org.authority` o `config.admin` (authority).
- Cambiar la authority aplica de inmediato a todos los programas de la org (D17).
- **Eventos:** `OrgStatusChanged { org, status }`, `OrgAuthorityChanged { org, old, new }`.

### `create_program(prog_id, params)`
- **Firma:** `org.authority`, payer.
- **params:** `kind, min_identity_level, points_enabled, expiry_mode, expiry_days, funding`.
- **Valida, en orden:** `expiry_mode ∈ {0, 1}`, `expiry_mode = 1` ⇒ `expiry_days > 0`, `min_identity_level <= 3`, `funding ∈ {0, 1}`, `kind <= 4` → `InvalidParams`.
- **Efecto:** crea `Program`; hace CPI a SAS `create_credential` (`name = SAS_CREDENTIAL_NAME`) con authority = PDA `["sas_auth", program]` firmando con `invoke_signed`, y signers autorizados = [esa misma PDA]; guarda `sas_credential`.
- **Evento:** `ProgramCreated`.

### `update_program(params)` · `set_program_status(status)`
- **Firma:** `org.authority`.
- **params editables:** `min_identity_level, points_enabled, expiry_mode, expiry_days, funding`. `kind` es inmutable. Mismas validaciones que `create_program` → `InvalidParams`.
- `set_program_status`: `status ∈ {0, 1, 2}` → `InvalidParams`. `Closed` es terminal (D26).
- El cambio de vencimiento aplica a la próxima verificación.
- **Eventos:** `ProgramUpdated`, `ProgramStatusChanged { program, status }`.

### `add_schema(index, anchor_level, expiry_secs, revocable, sas_schema_args?)`
- **Firma:** `org.authority`, payer.
- **Valida, en orden:** `index < MAX_SCHEMAS` → `SchemaIndexOutOfRange`; `index == program.schema_count` → `SchemaIndexOutOfRange`; `anchor_level ∈ {1, 3}` → `WrongAnchorLevel`; `expiry_secs >= 0` → `InvalidParams`; si `anchor_level = 3`, `sas_schema_args` presente → `InvalidParams`.
- **Efecto:** crea `SchemaConfig`. Si `anchor_level = 3`, hace CPI a SAS `create_schema` (`name = "s" + index`, versión 1, D23; firmando con `sas_auth`) y guarda `sas_schema`. Incrementa `schema_count`.
- **Evento:** `SchemaAdded`.

### `set_schema_paused(index, paused)`
- **Firma:** `org.authority`. **Evento:** `SchemaPaused { program, index, paused }`.

### `create_grant(signer, params)`
- **Firma:** `org.authority`, payer.
- **params:** `schemas_bitmask, facts_cap_per_period, points_allowed, max_points_per_sync, points_cap_per_period, period_secs, valid_from, valid_until, event_id, can_revoke`.
- **Valida:** `valid_from < valid_until`, `period_secs > 0`, bits del bitmask `< schema_count` → `InvalidParams`.
- **Efecto:** `period_start = now`, contadores en 0. **Evento:** `GrantCreated`.

### `update_grant(facts_cap_per_period, max_points_per_sync, points_cap_per_period, period_secs)`
- **Firma:** `org.authority`.
- **Valida:** `revoked_at == 0` → `GrantRevoked`; `period_secs > 0` → `InvalidParams`.
- **Efecto:** solo cambia esos cuatro campos. **No** toca `period_start` ni los contadores (D18). Si el cupo nuevo queda por debajo de lo ya usado, el grant simplemente no emite más en ese periodo.
- **Evento:** `GrantUpdated`.

### `revoke_grant()`
- **Firma:** `org.authority`.
- **Valida:** `revoked_at == 0` → `GrantRevoked` (D28; conserva el `revoked_at` original).
- **Efecto:** `revoked_at = now` (no se puede deshacer; para reactivar se crea otro grant con otra llave). **Evento:** `GrantRevoked`.

---

## Módulo facts

### Validación de grant (función interna `check_grant_for_fact(grant, schema, event_id, n)`)
En orden, cada paso con su propio error:
1. `grant.revoked_at == 0` → `GrantRevoked`
2. `valid_from <= now <= valid_until` → `GrantNotActive`
3. bit `schema.index` presente en `schemas_bitmask` → `SchemaNotAllowed`
4. `!schema.paused` → `SchemaPaused`
5. `grant.event_id == [0;16] || grant.event_id == event_id` → `EventMismatch`
6. reinicio de periodo si corresponde
7. `facts_used_in_period + n <= facts_cap_per_period` → `FactsCapExceeded`
8. `facts_used_in_period += n`

### `issue_attestation(schema_index, subject, event_id, data: Vec<u8>)` — nivel 3
- **Firma:** `grant.signer`, payer.
- **Valida, en orden:**
  1. `schema.anchor_level == 3` → `WrongAnchorLevel`
  2. `data.len() <= MAX_ATTESTATION_DATA` (256) → `DataTooLarge`
  3. `check_grant_for_fact(…, 1)` (pasos 1–8)
  4. calcula `nonce` (04-formatos); `attestation.key() == PDA ["attestation", sas_credential, sas_schema, nonce]` → `InvalidSasAccount`
  5. la attestation está vacía (`lamports == 0 && data_is_empty()`) → `DuplicateFact`
- **Efecto:** calcula `expiry` (`0` si `expiry_secs == 0`, si no `now + expiry_secs`) y hace CPI a SAS `create_attestation` firmando con `sas_auth`.
  ```rust
  let (expected, _) = Pubkey::find_program_address(
      &[SAS_ATTESTATION_SEED, sas_credential.key().as_ref(), sas_schema.key().as_ref(), nonce.as_ref()],
      &SAS_PROGRAM_ID);
  require_keys_eq!(attestation.key(), expected, OqError::InvalidSasAccount);
  require!(attestation.lamports() == 0 && attestation.data_is_empty(), OqError::DuplicateFact);
  ```
- **Evento:** `AttestationIssued { program, schema_index, subject, event_id, attestation, issuer }`.

### `revoke_attestation(schema_index, subject, event_id, reason: u8)`
- **Firma:** `org.authority`, o el signer de un grant (D22).
- **Valida, en orden:**
  1. `schema.revocable` → `NotRevocable`
  2. `attestation.key()` es la PDA esperada (mismo cálculo que en `issue_attestation`) → `InvalidSasAccount`
  3. la attestation existe (`data_len > 0`) y `owner == SAS_PROGRAM_ID` → `FactNotFound`
  4. si firma un grant: `revoked_at == 0` → `GrantRevoked`; vigencia → `GrantNotActive`; `can_revoke` → `Unauthorized`; schema en el bitmask → `SchemaNotAllowed`. Si firma otra llave que no es `org.authority` ni el signer del grant → `Unauthorized`.
- **Cuentas de la CPI a SAS `close_attestation`:** `payer` (relayer, recibe el rent), `authority` = `sas_auth` (firma con `invoke_signed`), `credential`, `attestation`, `event_authority` = PDA `["__event_authority"]` de SAS, `system_program`, `attestation_program` = SAS.
- **Efecto:** CPI a SAS `close_attestation` (el rent vuelve al relayer). **Evento:** `AttestationRevoked { …, reason }`.

### `commit_batch(schema_index, event_id, root, count, status_list_index)` — nivel 1
- **Firma:** `grant.signer`, payer.
- **Valida, en orden:**
  1. `schema.anchor_level == 1` → `WrongAnchorLevel`
  2. `count > 0` → `InvalidParams`
  3. `count <= MAX_BATCH` (8_192) → `BatchTooLarge`
  4. `check_grant_for_fact(…, count)` (pasos 1–8)
- Que exista el `StatusList` indicado lo garantiza la constraint de seeds `["status", program, status_list_index]` (falla con un error de Anchor, D24).
- **Efecto:** crea `BatchRoot` con `seq = schema.next_batch_seq` y luego `next_batch_seq += 1`.
- **Evento:** `BatchCommitted { program, schema_index, seq, root, count, issuer, event_id }`.

### `create_status_list(list_index)`
- **Firma:** `org.authority`, payer. Inicializa `bits` en 0. **Evento:** `StatusListCreated`.

### `revoke_batch_entry(schema_index, list_index, bit: u16, reason: u8)`
- **Firma:** `org.authority` o el signer de un grant (D22).
- **Valida, en orden:** `schema.anchor_level == 1` → `WrongAnchorLevel`; `schema.revocable` → `NotRevocable`; `bit < status_list.next_free` → `BitOutOfRange` (no se revocan bits nunca asignados); si firma un grant: `revoked_at == 0`, vigencia, `can_revoke`, schema en el bitmask (mismos errores que `revoke_attestation`).
- **Efecto:** pone el bit en 1 (idempotente). **Evento:** `BatchEntryRevoked { program, schema_index, list_index, bit, reason }`.

### `reserve_status_bits(schema_index, list_index, n: u16)`
- **Firma:** `org.authority` o el signer de un grant (D27).
- **Valida, en orden:**
  1. `schema.anchor_level == 1` → `WrongAnchorLevel`
  2. `n > 0` → `InvalidParams`; `n <= MAX_BATCH` → `BatchTooLarge`
  3. si firma un grant: `revoked_at == 0` → `GrantRevoked`; vigencia → `GrantNotActive`; schema en el bitmask → `SchemaNotAllowed`
  4. `next_free + n <= STATUS_LIST_BITS` → `StatusListFull`
- **Efecto:** `next_free += n`. Lo usa el batcher para asignar bits sin colisiones.
- **Evento:** `StatusBitsReserved { program, list_index, from, n }`.

---

## Módulo points

### `sync_points(wallet: Pubkey, new_total: u64)`
- **Firma:** `grant.signer`, payer. Cuenta `member` con `init_if_needed` (seeds `["member", program, wallet]`, con `wallet` tomado del argumento vía `#[instruction(wallet: Pubkey)]`, D29). Si es nueva (`member.wallet == default`), el handler fija `program`, `wallet` y `bump`.
- **Valida, en orden:**
  1. `program.points_enabled` → `PointsDisabled`
  2. `grant.revoked_at == 0` → `GrantRevoked`; `valid_from <= now <= valid_until` → `GrantNotActive`
  3. `grant.points_allowed` → `PointsNotAllowed`
  4. reinicio de periodo si corresponde
  5. `new_total >= member.synced_total` → `NonMonotonicTotal`
  6. `delta = new_total - synced_total`; `delta <= max_points_per_sync` → `SyncTooLarge`
  7. `points_used_in_period + delta <= points_cap_per_period` → `PointsCapExceeded`
- **Efecto:** `balance += delta`, `synced_total = new_total`, `last_activity_ts = now`, `program.total_released += delta`, `points_used_in_period += delta`. Con `delta == 0` solo actualiza la actividad.
- **Evento:** `PointsSynced { program, wallet, delta, new_total }`.

### `redeem(amount: u64, redemption_id: [u8;16])`
- **Firma:** `member.wallet` (el usuario, vía Privy), payer.
- **Valida, en orden:** `amount > 0` → `InvalidParams`; `member.balance >= amount` → `InsufficientBalance`.
- **Efecto:** `balance -= amount`, `total_redeemed += amount`, `program.total_redeemed += amount`, `last_activity_ts = now`.
- **Evento:** `Redeemed { program, wallet, amount, redemption_id }`.
- **Uso normal:** en la misma transacción que `sync_points` (ver flujo F4).

### `expire_member()`
- **Firma:** payer (cualquiera puede ejecutarla; el relayer la corre por cron).
- **Valida, en orden:** `program.expiry_mode == Inactivity` → `ExpiryDisabled`; `now - last_activity_ts > expiry_days * 86_400` → `NotExpired`; `balance > 0` → `NothingToExpire`.
- **Efecto:** `program.total_expired += balance`, `balance = 0`. **No** modifica `synced_total`.
- **Evento:** `PointsExpired { program, wallet, amount }`.

### `clawback(amount: u64, reason: u8)`
- **Firma:** `org.authority`.
- **Valida, en orden:** `amount > 0` → `InvalidParams`; `balance >= amount` → `InsufficientBalance`. Funciona aunque haya pausa (D20).
- **Efecto:** `balance -= amount`, `program.total_clawed_back += amount`.
- **Evento:** `PointsClawedBack { program, wallet, amount, reason }`.

---

## Eventos
`ConfigInitialized, PausedSet, AdminChanged, OrgCreated, OrgStatusChanged, OrgAuthorityChanged, ProgramCreated, ProgramUpdated, ProgramStatusChanged, SchemaAdded, SchemaPaused, GrantCreated, GrantUpdated, GrantRevoked, AttestationIssued, AttestationRevoked, BatchCommitted, StatusListCreated, StatusBitsReserved, BatchEntryRevoked, PointsSynced, Redeemed, PointsExpired, PointsClawedBack`

Toda instrucción que modifica estado emite exactamente uno de estos eventos.

## Errores (`#[error_code]`)
`ProgramPaused, OrgInactive, ProgramInactive, Unauthorized, InvalidParams, SchemaIndexOutOfRange, SchemaNotAllowed, SchemaPaused, WrongAnchorLevel, DataTooLarge, GrantRevoked, GrantNotActive, EventMismatch, FactsCapExceeded, DuplicateFact, FactNotFound, NotRevocable, StatusListFull, BitOutOfRange, BatchTooLarge, PointsDisabled, PointsNotAllowed, NonMonotonicTotal, SyncTooLarge, PointsCapExceeded, InsufficientBalance, ExpiryDisabled, NotExpired, NothingToExpire, InvalidSasAccount, MathOverflow`

Cada error se usa en al menos una validación de este documento. Si aparece un error sin uso o una validación sin error asignado, es un bug de la spec.

## Constantes
`MAX_SCHEMAS = 64`, `MAX_ATTESTATION_DATA = 256`, `MAX_BATCH = 8_192`, `STATUS_LIST_BITS = 8_192`, `SECONDS_PER_DAY = 86_400`, `SAS_PROGRAM_ID`, `SAS_CREDENTIAL_NAME = "oq"`, `SAS_SCHEMA_NAME_PREFIX = "s"`, `SAS_ATTESTATION_SEED = "attestation"`, `SAS_EVENT_AUTHORITY_SEED = "__event_authority"`. Toda la aritmética usa `checked_*` y devuelve `MathOverflow`.
