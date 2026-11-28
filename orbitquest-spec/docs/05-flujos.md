# 05 — Flujos de punta a punta

Actores: **Org** (panel de la organización), **Backend** (API + KMS + relayer), **Batcher** (job), **Indexer** (Helius webhooks → Postgres), **Usuario** (PWA + Privy).

## F1 — Alta de organización y programa
1. OrbitQuest crea la org en el backend; el backend genera la llave `org.authority` en KMS.
2. `create_org` (firma `config.admin`, desde el multisig o un ops key delegado).
3. La Org compra créditos o elige el plan gratuito → `funding = Prepaid | Sponsored` (off-chain).
4. `create_program` → crea el credential SAS por CPI.
5. `add_schema` por cada tipo de hecho (ej. 0 = asistencia nivel 1, 1 = título nivel 3).
6. `create_status_list(0)` si hay schemas de nivel 1.
7. Por cada actor (profesor, kiosco, POS, API): el backend genera una llave en KMS → `create_grant` con su alcance.
8. **Créditos:** cada paso descuenta créditos según la tabla de costos (06-tests.md › Costos).

## F2 — Primer ingreso del usuario a un programa
1. El usuario abre la PWA (por un link, tap NFC o QR) → login con Privy (email o Google).
2. El backend busca `member_wallets(user_id, program_id)`. Si no existe:
   - si el usuario no tiene wallets → se usa el índice 0 (Privy la crea en el login);
   - si ya tiene → la PWA llama `createWallet({ createAdditional: true })` y el backend guarda el índice y la dirección.
3. Si el programa exige `min_identity_level > 0` y el usuario no lo tiene, se lo manda al KYC (fase 2) antes de emitir nada.

Límite conocido: Privy solo permite pregenerar del lado del servidor la **primera** wallet; las adicionales se crean del lado del cliente.

## F3 — Asistencia con NFC (nivel 1)
1. El usuario acerca el celular a un tag NTAG 424 DNA → se abre una URL con parámetros SUN.
2. El backend valida el CMAC y que el contador SUN sea mayor al último visto (anti-replay); resuelve la wallet del usuario para ese programa (F2).
3. Se registra off-chain `attendance(program, event, wallet, checkin_ts)`. Se aplica dedupe por `(event, wallet)`.
4. Al cierre del evento (o cada N minutos), el Batcher:
   - llama `reserve_status_bits(schema_index, list, n)` (`n <= 8_192`);
   - arma las hojas y el árbol (04-formatos);
   - `commit_batch` firmado con la llave del grant del kiosco o evento.
5. El Indexer ve `BatchCommitted` → el backend entrega a cada usuario su credencial con la prueba (en la app y por API).
6. Si el programa da puntos por asistir: se suma al ledger off-chain de puntos (no hay tx on-chain).

## F4 — Ganar y canjear puntos
**Ganar (off-chain):** POS, API o una misión → `points_ledger(+n)`. Sin transacción on-chain.

**Canjear:**
1. El usuario elige un premio en la app → el backend crea `redemption(id, item, amount, status = pending)` y verifica el saldo off-chain.
2. El backend calcula `new_total = synced_total_onchain + saldo_offchain_no_sincronizado` y arma **una sola transacción**:
   - `ix1: sync_points(wallet, new_total)` — firma la llave del grant de puntos del programa (KMS);
   - `ix2: redeem(amount, redemption_id)` — firma la wallet del usuario;
   - fee payer = relayer.
3. El backend firma (relayer + grant) y manda la tx parcialmente firmada a la PWA → Privy `signTransaction` → la PWA la devuelve → el backend la envía.
4. El Indexer ve `Redeemed` → `redemption.status = confirmed` → el comercio ve el canje confirmado en su panel o POS.
5. Si la tx falla o expira el blockhash: `redemption.status = failed` y se reintenta desde el paso 2.

Invariante off-chain: `saldo_usuario = synced_total + no_sincronizado - total_redeemed - total_expired - total_clawed_back`, conciliado contra on-chain por el Indexer.

## F5 — Vencimiento por inactividad
- **Off-chain:** un cron diario marca como vencido el saldo no sincronizado de los usuarios inactivos (misma regla que el programa).
- **On-chain:** el mismo cron llama `expire_member` para los `Member` con `balance > 0` y `last_activity_ts` vencido.
- El vencimiento no toca `synced_total`. Por eso un `sync_points` posterior solo suma puntos nuevos.

## F6 — Emisión de un título (nivel 3)
1. Registros académicos aprueba el egreso en el panel → el backend usa la llave del grant de "registros".
2. `issue_attestation(schema = degree, subject = wallet del egresado en ese programa, event_id = 0, data)`.
3. El egresado ve la constancia en la app; puede compartir un link de verificación.

## F7 — Revocación
- **Nivel 3:** `revoke_attestation` (cierra la cuenta SAS) con `reason`.
- **Nivel 1:** `revoke_batch_entry(list, bit, reason)`.
- **Llave comprometida:** `revoke_grant` y luego `create_grant` con una llave nueva. Lo emitido antes sigue siendo válido (D19); para invalidarlo, el indexer lista los eventos `AttestationIssued` y `BatchCommitted` de esa llave y se revocan uno por uno.
- **Durante un incidente:** `set_paused(true)` detiene emisión y canje, pero revocaciones y `clawback` siguen funcionando (D20).

## F8 — Verificación por terceros
- Endpoint público `GET /verify?cred=...` y SDK TS `@orbitquest/verify` que ejecuta los pasos de 04-formatos › Verificación, leyendo la cadena por RPC. No depende de la BD de OrbitQuest, salvo para resolver qué organización está detrás del `Program`.

## F9 — Usuario pierde el acceso (D6)
- No hay recuperación. Si la organización tiene registros propios (ej. universidad), puede reemitir los hechos a la nueva wallet del usuario con la misma `event_id`. Para nivel 1 entra en un lote nuevo; para nivel 3 cambia el `subject`, así que el nonce no choca.
