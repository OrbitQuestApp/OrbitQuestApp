# OrbitQuest — Smart Contracts (Solana)

Infraestructura on-chain multi-tenant para **hechos verificables** (asistencia, actividades curriculares, títulos) y **puntos** (fidelización, XP). El mismo núcleo sirve a empresas, universidades, eventos y gobiernos. Público objetivo: **usuarios no cripto**, así que la simplicidad manda.

**La especificación completa está en `docs/`. Léela antes de implementar y no inventes decisiones que no estén ahí; si algo falta, pregunta.**

| Archivo | Contenido |
|---|---|
| `docs/01-decisiones.md` | Decisiones y su motivo (fuente de verdad) |
| `docs/02-cuentas.md` | Cuentas, seeds, campos, tamaños, rent |
| `docs/03-instrucciones.md` | Ficha por instrucción, validaciones en orden, eventos, errores |
| `docs/04-formatos.md` | Nonce SAS, hojas merkle, payloads, credencial off-chain, verificación |
| `docs/05-flujos.md` | Flujos de punta a punta (alta, NFC, canje, vencimiento, revocación) |
| `docs/06-tests.md` | Plan de tests y tabla de costos |

## Stack
- Anchor 1.x estable (`@anchor-lang/core` en TS). Un solo programa: `programs/oq_core` con módulos `registry`, `facts`, `points`.
- Solana Attestation Service (SAS) para attestations de nivel 3 — https://solana.com/docs/tools/attestations
- Clientes TS con Codama — https://github.com/codama-idl/codama + `@solana/kit`.
- Tests: LiteSVM (unitarios) + test-validator con SAS (integración) + fuzzing.
- Wallets y login: Privy embedded wallets, una wallet HD por usuario y programa — https://privy.io
- Upgrade authority y `Config.admin`: multisig Squads — https://squads.so

## Reglas no negociables
1. **Nada de PII on-chain.** Solo hashes, raíces y referencias.
2. **Hechos ≠ puntos.** Los hechos son attestations (nivel 3) o hojas de lotes merkle (nivel 1). Los puntos son el saldo de una PDA `Member`; **no son tokens SPL**.
3. **El sujeto es la wallet Privy de ese usuario en ese programa** (seudónimo por programa). No hay `Identity` on-chain y no hay recuperación.
4. **Toda emisión y todo sync pasa por un `IssuerGrant`** (schemas, cupo por periodo, vigencia, evento). La llave del grant firma la tx.
5. **La PDA `["sas_auth", program]` es la authority y el único signer del credential SAS.** Nunca agregar signers externos al credential.
6. **El relayer de OrbitQuest es el fee payer y paga el rent** de todo. El usuario solo firma `redeem`.
7. `synced_total` es monotónico; el vencimiento nunca lo reduce.
8. Los grants nunca se cierran (solo `revoked_at`). Sus campos de alcance y vigencia son inmutables (D18).
9. No existe `program.authority`: todo lo administra `org.authority` (D17).
10. Antes de cualquier CPI a SAS, verificar owner y que la cuenta destino esté vacía: una CPI fallida no se puede capturar.

## Convenciones
- Seeds y constantes en `constants.rs`; nada de strings sueltos.
- Un error tipado por invariante (lista en `03-instrucciones.md`; cada error tiene al menos un uso). Aritmética siempre con `checked_*` → `MathOverflow`.
- `emit!` en toda mutación (el indexer depende de eso).
- Constraints `address = parent.field` (no `has_one`, deprecado en Anchor 1.x) y seeds explícitas en cada cuenta. `UncheckedAccount` solo para cuentas SAS, con `/// CHECK:` y verificación de owner.
- Constraints solo para validaciones estructurales; las validaciones de la spec van en el handler con `require!`, en el orden exacto listado (D24). Los tests verifican qué error sale.
- Nunca invocar `ChangeSchemaStatus`, `ChangeAuthorizedSigners` ni `ChangeSchemaVersion` de SAS (D25).
- Cada instrucción tiene sus tests en `tests/` según `06-tests.md` antes de darla por terminada.

## Fuera del MVP (no implementar)
Catálogo y escrow on-chain, coaliciones, premios en USDC, Token-2022, niveles de anclaje 0 y 2, claims offline ed25519, ZK, KYC on-chain automático, recuperación de cuentas.
