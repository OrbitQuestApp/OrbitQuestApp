# 06 — Plan de tests y costos

Herramientas: **LiteSVM** para tests unitarios del programa (rápidos, en proceso), **solana-test-validator + SAS desplegado** para integración (CPIs reales a SAS), **fuzzing** antes de mainnet sobre `sync_points`, `redeem`, `expire_member` y la validación de grants.

## Tests por instrucción (mínimos)

### registry
- `create_org`: solo el admin; sin duplicados.
- `create_program`: solo `org.authority`; crea el credential SAS con `sas_auth` como authority y único signer; `expiry_mode = Inactivity` con `days = 0` falla.
- `add_schema`: índice fuera de orden falla; índice 64 falla; nivel 2 falla en el MVP; nivel 3 crea el schema SAS.
- `create_grant`: bitmask con bits ≥ `schema_count` falla; `valid_from >= valid_until` falla.
- `revoke_grant`: luego todo uso falla con `GrantRevoked`; no se puede revertir.

### facts
- `issue_attestation`: OK con un grant válido; **duplicado** falla con `DuplicateFact`; schema no permitido; schema pausado; nivel incorrecto; `event_id` distinto al del grant; grant fuera de vigencia (antes y después); cupo excedido; cupo reiniciado tras `period_secs`; `data` > 256 bytes; `config.paused`.
- `revoke_attestation`: schema no revocable falla; un grant sin `can_revoke` falla; el rent vuelve al payer.
- `commit_batch`: `count = 0` falla; `count > 8192` falla; `count` consume el cupo completo de una vez; `seq` se incrementa; status list inexistente falla.
- `revoke_batch_entry`: `bit >= next_free` falla (`BitOutOfRange`); schema de nivel 3 falla (`WrongAnchorLevel`); idempotente si ya está revocado.
- **Merkle (off-chain + on-chain):** prueba válida; prueba de una hoja de otro lote; hoja alterada en un byte; árbol impar; un nodo interno usado como hoja (el prefijo lo impide).

### points
- `sync_points`: crea el `Member` la primera vez; `new_total` menor falla (`NonMonotonicTotal`); `delta = 0` solo actualiza la actividad; `delta > max_points_per_sync` falla; cupo de puntos excedido; `points_enabled = false` falla; grant sin `points_allowed` falla.
- `redeem`: firma de otra wallet falla; saldo insuficiente; `amount = 0` falla; `sync + redeem` en la misma tx funciona; un `redemption_id` repetido **no** se bloquea on-chain (dedupe off-chain), así que hay que testear que el backend no envíe el mismo id dos veces.
- `expire_member`: antes de tiempo falla (`NotExpired`); `expiry_mode = None` falla; justo en el límite (`==`) no vence; después de vencer, `sync` suma solo lo nuevo.
- `clawback`: solo `org.authority`; no puede dejar el saldo negativo.
- **Invariantes (fuzz):** para cada programa, `total_released = Σ synced_total` y `Σ balance = total_released - total_redeemed - total_expired - total_clawed_back`.

### correcciones de la revisión (D17–D22)
- `issue_attestation` duplicado devuelve exactamente `DuplicateFact` (pre-check), no un error de SAS.
- `update_grant` no cambia `period_start` ni los contadores; intentar cambiar un campo inmutable no es posible (no está en los params).
- Tras `set_org_authority`, la llave antigua ya no puede administrar ningún programa de la org y la nueva sí.
- Con `config.paused = true`: fallan emisión, `reserve_status_bits`, sync, redeem y expire; funcionan `revoke_*`, `clawback` y `revoke_grant`.
- Org suspendida: el mismo comportamiento que la pausa, solo para esa org; otras orgs no se ven afectadas.
- Revocar con un grant sin el schema en el bitmask → `SchemaNotAllowed`; con un grant vencido → `GrantNotActive`; `bit >= next_free` → `BitOutOfRange`.
- Cada instrucción que muta emite exactamente un evento (test genérico sobre los logs).

### correcciones D23–D29
- `create_program`: el credential queda en `["credential", sas_auth, "oq"]` con `authorized_signers == [sas_auth]`.
- `add_schema` nivel 3: el schema SAS queda en `["schema", credential, "s<index>", [1]]`.
- `issue_attestation`: cuenta de attestation con otra dirección → `InvalidSasAccount`; orden de errores: `WrongAnchorLevel` → `DataTooLarge` → errores del grant → `InvalidSasAccount` → `DuplicateFact`.
- `revoke_attestation`: attestation inexistente → `FactNotFound`; el payer recibe el rent.
- Orden D24: con una cuenta de seeds incorrectas y además un parámetro inválido, sale el error de Anchor (`ConstraintSeeds`), no el de la spec.
- Programa `Closed`: `set_program_status(Active)` falla con `ProgramInactive`; `create_grant`, `add_schema`, `update_grant` también; `revoke_*` y `clawback` funcionan.
- `reserve_status_bits`: schema de nivel 3 → `WrongAnchorLevel`; `n = 0` → `InvalidParams`; `n > 8192` → `BatchTooLarge`; grant sin el schema → `SchemaNotAllowed`; pasarse de 8192 → `StatusListFull`.
- `revoke_grant` dos veces → `GrantRevoked` y `revoked_at` no cambia.
- `sync_points` con `Member` existente no reescribe `program`, `wallet` ni `bump`; con otra `wallet` en el argumento deriva otra PDA.

### seguridad general
- Cuentas de otro programa u org pasadas como parámetros (cross-tenant) deben fallar en las constraints `has_one` / seeds.
- `UncheckedAccount` solo para cuentas SAS, verificando `owner == SAS_PROGRAM_ID`.
- El relayer no puede emitir nada sin la firma del grant.

## Tabla de costos (para el sistema de créditos)

Fórmula de rent: `(bytes + 128) × 6_960` lamports. Fee base: 5_000 lamports por firma, más priority fee.

| Operación | Rent nuevo | Firmas | Costo aprox. en SOL |
|---|---|---|---|
| `create_org` | Organization | 2 | 0.00136 |
| `create_program` | Program (130 B) + credential SAS (75 B: 1 + 4+32 signers + 32 + 4+2 nombre) | 2 | ~0.0032 |
| `add_schema` (nivel 3) | SchemaConfig + schema SAS | 2 | ~0.0040 (verificar) |
| `create_grant` | IssuerGrant | 2 | 0.00206 |
| `create_status_list` | StatusList (8_192 entradas) | 2 | 0.00836 |
| `commit_batch` | BatchRoot | 2 | 0.00192 por lote (≈ 0.00000023 por asistencia con 8_192) |
| `issue_attestation` | attestation SAS (173 + len B) | 2 | ~0.00255 por título con 64 B de datos |
| `sync_points` (primera vez) | Member | 2 | 0.00163 por miembro que canjea |
| `sync + redeem` posteriores | — | 3 | 0.000015 |
| `expire_member` | — | 1 | 0.000005 |

Los créditos se cobran con margen sobre esta tabla, convertida a moneda local al precio de SOL del momento. El plan gratuito (`Sponsored`) tiene un cupo mensual de créditos que paga OrbitQuest.
