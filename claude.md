# OrbitQuest — Plan de construcción del MVP en Stellar

> **OrbitQuest**: misiones de marca verificadas con NFC en comercios, con premios en vales NFT sobre Stellar.
> Versión 1 · 2 de diciembre de 2026 · **Propuesta v2 en revisión: ver §10**

---

## 0. Decisiones cerradas

| Tema | Decisión |
|---|---|
| Nombre | **OrbitQuest** (dominio: `orbitquest.lat`) |
| Cadena | **Stellar / Soroban**. Se abandona la versión en Solana |
| Propuesta de valor | Misiones de marca + uso diario del comercio (misión de recurrencia = tarjeta de sellos) |
| Verificación de presencia | Tags **NFC NTAG 424 DNA con SUN/CMAC**, validados en el backend |
| Premio | **Vale NFT** canjeable por producto o descuento |
| Privacidad | Visitas off-chain; vales asociados a **IDs opacos por programa**; nada on-chain ligado a la persona salvo que ella lo pida |
| Wallet | **Invisible por defecto** (custodia en el contrato). `claim_to_wallet` es opcional para quien quiera el NFT en su propia wallet |
| Login | Email (OTP) o passkey. **Sin Privy en el MVP** |
| Fees | Las paga un **relayer** de OrbitQuest; el usuario nunca necesita XLM |
| Modelo de negocio | Comercio gratis o con créditos prepagos; la marca paga por visita verificada o canje; parte se comparte con el comercio |

### Fuera del MVP
Tokens fungibles intercambiables, USDC (camino previsto en §10.8), API pública para terceros, coalición/canje entre marcas, pruebas ZK de presencia, misiones de redes sociales.

---

## 1. Arquitectura

```
┌──────────────────┐
│ App usuario (PWA)│──┐
├──────────────────┤  │     ┌──────────────────────────┐     ┌─────────────┐     ┌────────────────────┐
│ Modo cajero      │──┼────►│ Backend Next.js          │────►│ Relayer     │────►│ Soroban            │
├──────────────────┤  │     │ + Postgres (Drizzle)     │     │ (paga fees) │     │ oq_core        │
│ Panel marca/     │──┘     │ + verificación NFC SUN   │     └─────────────┘     │ oq_collectibles│
│ comercio         │        │ + jobs (emisión, raíces) │                         │ (SEP-50)           │
└──────────────────┘        └──────────────────────────┘                         └────────────────────┘
        ▲                                                                               │
        │                        claim_to_wallet (opcional) ──► Wallet del usuario ◄────┘
  Toque NFC ──► URL SUN ──► /api/tap
```

**Regla de oro:** misiones, visitas y progreso viven **off-chain**. On-chain solo van:
1. los **vales** (emisión, canje, reclamo),
2. una **raíz merkle diaria por programa** con el conteo de visitas verificadas, que permite auditar sin exponer personas.

---

## 2. Contratos Soroban (Rust)

Workspace: `contracts/` con dos crates.

### 2.1 `oq_core`

**Storage**

| Clave | Tipo | Notas |
|---|---|---|
| `Config` (instance) | `{ admin: Address, relayer: Address, collectibles: Address, next_voucher_id: u64 }` | |
| `Program(id: u32)` (persistent) | `{ owner: Address, active: bool, name_hash: BytesN<32> }` | Comercio o marca |
| `Operator(program, Address)` (persistent) | `bool` | Cajeros y operadores autorizados |
| `Voucher(id: u64)` (persistent) | `{ program: u32, campaign: BytesN<32>, holder: BytesN<32>, status: Active \| Redeemed \| Claimed, expires_at: u64 }` | `holder = sha256(userId ‖ sal_del_programa)` |
| `DailyRoot(program, day: u32)` (persistent) | `{ root: BytesN<32>, count: u32 }` | `day` = días desde epoch |

**Funciones**

| Función | Auth | Descripción |
|---|---|---|
| `init(admin, relayer, collectibles)` | — (una vez) | Configuración inicial |
| `register_program(id, owner, name_hash)` | admin | Alta de comercio o marca |
| `set_program_active(id, active)` | admin u owner | Pausar o reactivar |
| `set_operator(program, op, enabled)` | owner | Gestión de cajeros |
| `issue_vouchers(program, items: Vec<(holder, campaign, expires_at)>) -> Vec<u64>` | relayer | Emisión en lote (máx. ~50 por tx) |
| `redeem(voucher_id)` | relayer | Requiere `status == Active` y que no esté vencido → `Redeemed` |
| `commit_root(program, day, root, count)` | relayer | Una sola vez por (programa, día) |
| `claim_to_wallet(voucher_id, to: Address, metadata_uri: String)` | relayer **y** `to.require_auth()` | Marca `Claimed` y mintea el NFT SEP-50 en `oq_collectibles` con el mismo id |
| `get_voucher(id)`, `get_root(program, day)` | — | Lectura |

**Eventos**: `voucher_issued(program, id, campaign)`, `voucher_redeemed(program, id)`, `voucher_claimed(program, id)`, `root_committed(program, day, count)`.
Los eventos **no** incluyen `holder` ni datos de la persona.

**Errores**: `NotAuthorized`, `ProgramInactive`, `VoucherNotFound`, `VoucherNotActive`, `VoucherExpired`, `RootAlreadyCommitted`, `BatchTooLarge`.

**TTL**: extender la TTL de las entradas persistentes al escribirlas. Un job mensual extiende las de vales activos. Los vales vencidos o canjeados pueden dejar expirar su entrada.

### 2.2 `oq_collectibles` (SEP-50)

- Basado en **OpenZeppelin Stellar Contracts** ([openzeppelin.com](https://www.openzeppelin.com/networks/stellar)): `NonFungible` + `Burnable` + `Enumerable` + control de acceso.
- Solo `oq_core` puede llamar a `mint`.
- `token_uri` apunta a metadatos JSON en IPFS (p. ej. Pinata, [pinata.cloud](https://pinata.cloud)) con **metadatos genéricos**: nombre de la campaña, imagen, programa. Sin sucursal ni hora.
- **Canje de un vale ya reclamado**: el cajero escanea y el usuario firma `burn` desde su wallet. El backend verifica que el `token_id` corresponda a un vale `Claimed` y no vencido, y registra el canje.

### 2.3 Tests mínimos
- Flujo feliz: registrar programa → emitir → canjear.
- No se puede canjear dos veces, ni un vale vencido, ni sin auth del relayer.
- `claim_to_wallet` sin firma de `to` → falla. Con firma → NFT minteado y el vale queda `Claimed`.
- Un vale `Claimed` no se puede canjear por `redeem` (solo por `burn`).
- `commit_root` duplicado → falla.
- Lote mayor al límite → `BatchTooLarge`.

### 2.4 Tooling
- `stellar` CLI para build, deploy e invocaciones.
- `stellar contract bindings typescript` para generar el cliente TS (reemplaza a Codama).
- SDK: `@stellar/stellar-sdk`.

### 2.5 Estado de la implementación (3 dic 2026)

Los dos contratos de esta sección (v1) están implementados en `contracts/`, con 27 tests que pasan y build WASM.

**Desplegados en testnet el 5 dic 2026** (redespliegue con los nombres de OrbitQuest; los contratos del 4 dic quedan abandonados):

| Contrato | Dirección | Alias CLI |
|---|---|---|
| `oq_core` | `CBNY7V2CHQFQYZFUOVKFFHIOMQQJRSU6FZPHPLSXI6KZNGNQB2E3U3FE` | `oq_core` |
| `oq_collectibles` ("OrbitQuest Vales", `OQ`) | `CC2Q55GGDKE7FKMRX45H6H5TGUZFUYNDOPJSWB2VSLUTCCHJXZYJ5EFM` | `oq_collectibles` |

Admin: identidad `oq-admin`. Relayer: identidad `oq-relayer`. Programas registrados: `1` Café Tropical (`ct`), `2` Cervecería Sur (`cs`), `3` Comunidad UPDS (`up`); por ahora su owner es `oq-admin`. El vale `1` es una prueba de humo del backend (no existe en la base de datos).

Diferencias con lo descrito arriba:

| Tema | Plan | Implementación | Por qué |
|---|---|---|---|
| SDK | soroban-sdk 29 | **soroban-sdk 28** | OpenZeppelin `stellar-tokens` 0.8.0 (la última) depende de la 28 |
| Configuración inicial | `init(...)` | **Constructor** `__constructor(admin, relayer, collectibles)` | Se ejecuta al desplegar: nadie puede adelantarse a llamar `init` |
| Pausar programa | `set_program_active(id, active)` | `set_program_active(caller, id, active)` | El contrato necesita saber si firma el admin o el owner |
| Lote de vales | tupla `(holder, campaign, expires_at)` | struct `VoucherRequest` | Cliente TypeScript más claro |
| Ids | `u64` | `u64`, pero limitado a `u32::MAX` | Los NFT de OpenZeppelin usan ids `u32` |
| Funciones extra | — | `set_relayer`, `set_admin`, `upgrade`, `extend_vouchers_ttl`, `is_operator`, `get_program`, `get_config` | Rotar la llave del relayer, actualizar el contrato, job de TTL |
| Errores extra | — | `ProgramNotFound`, `ProgramAlreadyExists`, `VoucherIdOverflow`, `InvalidExpiry` | |
| Programa pausado | — | Bloquea emitir, canjear y reclamar; **no** bloquea `commit_root` | Que la auditoría diaria no se corte |

Orden de despliegue (los contratos se referencian entre sí): `oq_collectibles` → `oq_core` → `set_minter(oq_core)` en la colección. Comandos en `AGENTS.md`.

> La sección 10 propone una **v2** del contrato (campañas con presupuesto y puntos on-chain). Si se aprueba, `oq_core` cambia antes del despliegue a mainnet.

---

## 3. Backend (Next.js + Postgres/Drizzle — se reutiliza el repo actual)

### 3.1 Esquema

```
users            (id, email, passkey_credentials, created_at)
program_salts    (user_id, program_id, salt)            -- para holder = sha256(user_id ‖ salt)
programs         (id, onchain_id, type: merchant|brand, name, owner_user_id, active)
locations        (id, program_id, name, address)
nfc_tags         (id, uid, location_id, key_ref, last_counter, active)
missions         (id, program_id, type: visit|route|recurrence, title, image_url,
                  config jsonb, reward_campaign, starts_at, ends_at, cap, sponsored_by_program_id)
mission_steps    (id, mission_id, location_id, order)
checkins         (id, user_id, tag_id, mission_id, counter, created_at)
progress         (user_id, mission_id, steps_done, completed_at)
vouchers         (id, onchain_id, user_id, program_id, campaign, status, expires_at,
                  issued_tx, redeemed_tx, claimed_to_address, claimed_tx)
redeem_tokens    (id, voucher_id, token_hash, expires_at, used_at)   -- QR de un solo uso
daily_roots      (program_id, day, root, count, tx_hash)
operators        (user_id, program_id, role: owner|cashier)
```

### 3.2 Endpoints

| Endpoint | Uso |
|---|---|
| `POST /api/auth/otp`, `POST /api/auth/verify`, `/api/auth/passkey/*` | Login (p. ej. Better Auth, [better-auth.com](https://www.better-auth.com), o SimpleWebAuthn) |
| `GET /api/missions` | Misiones activas cerca o por programa |
| `GET /t?p=…&c=…` → `POST /api/tap` | **Verificación NFC SUN** y registro del check-in |
| `GET /api/me/progress`, `GET /api/me/vouchers` | Progreso y vales del usuario |
| `POST /api/vouchers/:id/redeem-token` | Genera un QR de un solo uso (válido ~2 min) |
| `POST /api/cashier/redeem` | El cajero escanea el QR → validación → `redeem` on-chain |
| `POST /api/vouchers/:id/claim` | Arma la tx `claim_to_wallet` para que firme la wallet del usuario |
| `POST /api/admin/missions`, `GET /api/admin/metrics` | Panel |

### 3.3 Verificación NFC (SUN)
1. El tag NTAG 424 DNA abre `https://orbitquest.lat/t?p=<PICCData cifrado>&c=<SDMMAC>`.
2. El backend descifra `p` con la llave de metadatos (AES-128) y obtiene **UID + contador**.
3. Deriva la llave de sesión con la llave de archivo del tag y recalcula el **CMAC** → debe coincidir con `c`.
4. Exige `contador > last_counter` (anti-replay) y actualiza el valor.
5. Exige sesión de usuario; si no la hay, guarda el toque pendiente, pide login y luego lo aplica.
6. Rate limit por usuario y tag (p. ej. 1 check-in por tag cada X horas, configurable por misión).

Llaves: **una por tag, derivada de una llave maestra** (KDF con el UID). La llave maestra va en el gestor de secretos, nunca en el repo.

### 3.4 Jobs
- **Cada hora:** emitir en lote los vales de misiones completadas (`issue_vouchers`).
- **Diario (00:05):** construir el árbol merkle de los check-ins del día por programa y llamar a `commit_root`.
- **Mensual:** extender la TTL de los vales activos.
- **Monitoreo:** saldo de XLM del relayer, con alerta si baja de un umbral.

### 3.5 Relayer
- Una cuenta Stellar dedicada con saldo de XLM. Firma y paga todas las transacciones del backend.
- La secret key va en el gestor de secretos del hosting.
- Proveedor RPC de Soroban: plan gratuito para el piloto.

---

## 4. Frontend (PWA — se reutilizan las pantallas actuales)

**Usuario**
- Login (email OTP / passkey).
- Lista de misiones, detalle y progreso (visita, recorrido, recurrencia).
- Pantalla de "toque exitoso" con animación (la "magia").
- Mis vales → mostrar QR de canje.
- Colección (vales canjeados y activos como coleccionables).
- **Reclamar a mi wallet**: conectar Freighter ([freighter.app](https://www.freighter.app)) vía Stellar Wallets Kit ([stellarwalletskit.dev](https://stellarwalletskit.dev)), firmar `claim_to_wallet`.

**Modo cajero** (rol `cashier`)
- Escanear QR → ✅ / ❌ con el nombre del premio.
- Historial de canjes del día.

**Panel marca/comercio** (rol `owner`)
- Crear y editar misiones (tipo, pasos/locales, premio, vigencia, cupo).
- Gestionar locales y tags NFC.
- Métricas: visitas verificadas, usuarios únicos, recurrencia, misiones completadas, canjes.
- Enlace "verificar en Stellar" a las raíces diarias.

---

## 5. Privacidad (resumen)
- Ninguna visita on-chain; solo raíces merkle agregadas.
- `holder` es un hash con sal por programa, así que no se puede vincular al mismo usuario entre programas.
- Emisión en lote por hora para evitar correlación temporal.
- Metadatos genéricos en los NFTs.
- Publicar en una wallet propia es siempre **voluntario** (`claim_to_wallet`).
- Las marcas y comercios ven **datos agregados**; los datos individuales solo con consentimiento.

---

## 6. Cronograma (5 semanas)

### Semana 1 — Base
- [x] Registrar el dominio `orbitquest.lat` (verificado en Resend para el envío de emails)
- [ ] Pedir 20–30 tags NTAG 424 DNA (algunos anti-metal) + lector USB ACR1252U
- [ ] Workspace de contratos; `oq_core` con storage, programas, emisión y canje
- [ ] Tests del flujo feliz y de casos de error
- [ ] Deploy en **testnet**
- [ ] Migración del esquema Drizzle

### Semana 2 — Misiones y NFC
- [ ] `/t` + `/api/tap` con verificación SUN real
- [ ] Motor de misiones: visita, recorrido, recurrencia
- [ ] Login email OTP / passkey
- [ ] Pantallas de misiones, progreso y toque exitoso

### Semana 3 — Vales
- [ ] Job de emisión en lote
- [ ] QR de canje de un solo uso + modo cajero + `redeem` on-chain
- [ ] Pantalla "Mis vales"
- [ ] Job de `commit_root`

### Semana 4 — Coleccionables y panel
- [ ] `oq_collectibles` (SEP-50, OpenZeppelin) + tests
- [ ] `claim_to_wallet` + flujo con Freighter
- [ ] Canje de vales reclamados (burn firmado por el usuario)
- [ ] Panel: crear misiones, gestionar tags, métricas

### Semana 5 — Piloto
- [ ] Revisión de seguridad del contrato (checklist + pruebas de abuso)
- [ ] Piloto interno con tags reales
- [ ] Deploy en **mainnet** + fondeo del relayer
- [ ] Alta de 3–5 comercios (misión de recurrencia siempre activa) + 1 marca (misión de visita patrocinada)

---

## 7. Costos operativos estimados (piloto: 5 comercios, ~500 usuarios/mes)

| Concepto | Estimado |
|---|---|
| Transacciones Soroban (emisión, canje, raíces) | ~USD 15–20/mes |
| Despliegue de contratos | ~USD 2–5, una sola vez |
| Login | USD 0 (sin Privy) |
| Tags NFC + lector | Gasto único, pocos dólares por tag |
| IPFS / RPC | Planes gratuitos |

*(No incluye hosting, servidores ni dominios.)*

---

## 8. Métricas de éxito del piloto
1. % de comercios que usan el modo cajero **todos los días** durante 4 semanas.
2. Recurrencia: visitas por usuario por mes en la misión de sellos.
3. Visitas verificadas en la misión patrocinada por la marca.
4. Tasa de canje (vales canjeados / emitidos).
5. Disposición de la marca a pagar por visita verificada (precio a validar).

---

## 9. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| Fraude en check-ins | SUN/CMAC + contador anti-replay + rate limit + check-ins con sesión |
| El comercio abandona la app | Misión de recurrencia siempre activa + ingresos por misiones patrocinadas |
| Pérdida de la llave del relayer | Gestor de secretos + rotación + saldo acotado |
| Fallo del contrato | Tests, pausa por programa, revisión antes de mainnet; auditoría después (SCF Audit Bank) |
| Regulación | Los vales se respaldan con producto, no con dinero; los tokens intercambiables quedan fuera del MVP |
| Correlación de privacidad | Hash con sal por programa, emisión en lote, metadatos genéricos |
---

## 10. Propuesta v2 — Campañas, puntos on-chain y transparencia (en revisión)

> **Estado:** propuesta, **no implementada**. Nada de esta sección reemplaza las anteriores hasta que se cierren las preguntas de la §10.9.

### 10.1 Por qué

Las marcas van a **financiar activaciones** (misiones patrocinadas en comercios). Para venderles eso y, más adelante, mover dinero real (stablecoins), hace falta poder demostrar, sin pedir confianza ciega en OrbitQuest:

1. **cuánto** comprometió la marca en cada activación,
2. **cuánto** se entregó y se canjeó,
3. que lo entregado corresponde a **actividad real verificada** (toques NFC),
4. **a quién** se le pagó (el comercio que entregó el premio).

Lo que tiene que ser verificable es **el dinero de la marca**, no la vida de cada usuario. Ese principio guía todo el diseño.

### 10.2 Glosario

| Término | Qué es |
|---|---|
| **Programa** | Un comercio o una marca registrados en el contrato (ya existe en v1) |
| **Campaña** | Una activación con presupuesto: quién la paga (*sponsor*), dónde aplica, cuánto puede repartir y hasta cuándo |
| **Punto** | Unidad de recompensa de una campaña. **Intransferible**: no se puede enviar a otra persona ni vender. No es un token de mercado |
| **Vale** | Lo que el usuario canjea en caja. Se obtiene gastando puntos. Puede quedarse en custodia o reclamarse como NFT (v1) |
| **Holder** | Identificador opaco del usuario dentro de un programa: `sha256(userId ‖ sal_del_programa)`. No permite saber quién es la persona ni cruzarla entre programas |
| **Relayer** | Cuenta de OrbitQuest que firma y **paga las comisiones** de las transacciones, para que el usuario nunca necesite XLM ni wallet |
| **Admin** | Cuenta de OrbitQuest para tareas raras: registrar programas, rotar el relayer, actualizar el contrato. Separada del relayer |
| **Raíz diaria** | Huella (raíz merkle) de todos los check-ins del día de un programa. Permite probar que un dato estaba incluido sin publicar los datos |

### 10.3 Qué vive dónde

| Dato | v1 (implementada) | v2 (propuesta) |
|---|---|---|
| Visitas y progreso de misiones | Off-chain + raíz diaria | **Igual** |
| Presupuesto de la marca | No existe | **On-chain, por campaña** |
| Puntos emitidos y canjeados (totales) | No existe | **On-chain, por campaña** |
| Puntos de cada usuario | Off-chain (Postgres) | **A decidir** (§10.7): on-chain con holder opaco, o dentro de la raíz diaria |
| Vales | On-chain | On-chain, ahora se obtienen **gastando puntos** |
| NFT | Opcional (`claim_to_wallet`) | Igual |
| Dinero (stablecoins) | Fuera del MVP | Fase posterior (§10.8): solo **marca → comercio** |

### 10.4 Ejemplo de una activación

*Bebidas Andinas* patrocina una misión en *Cervecería Sur*: "visita el local 3 veces y gana un 2×1".

1. **Alta.** Bebidas Andinas crea la campaña: presupuesto de 10.000 puntos, vigente del 1 al 31 de diciembre, aplicable en Cervecería Sur, 1 punto = USD 0,01 de referencia. Queda on-chain y cualquiera puede leerla.
2. **Actividad.** Los usuarios tocan el tag NFC. El backend verifica cada toque (SUN/CMAC) y lo guarda off-chain. Cada noche se publica la raíz diaria.
3. **Acreditación.** Cada hora el relayer acredita los puntos ganados en lote. El contrato **descuenta del presupuesto** y rechaza cualquier acreditación que lo exceda.
4. **Canje.** Un usuario con 400 puntos pide el 2×1. En una sola operación atómica se gastan sus 400 puntos y se emite un vale.
5. **Caja.** El cajero escanea el QR y el vale queda canjeado on-chain, registrado como entregado en Cervecería Sur.
6. **Rendición de cuentas.** Bebidas Andinas ve on-chain: 10.000 comprometidos, 6.200 emitidos, 4.000 canjeados en Cervecería Sur. Si quiere auditar más a fondo, OrbitQuest le entrega los datos de visitas y la marca comprueba contra las raíces diarias que cada punto vino de un toque real.

### 10.5 Cambios en `oq_core`

**Storage nuevo**

| Clave | Tipo | Notas |
|---|---|---|
| `Campaign(id: u32)` | `{ sponsor: Address, program: u32, budget: u64, issued: u64, redeemed: u64, point_value: i128, starts_at: u64, ends_at: u64, active: bool }` | `point_value` en unidades de USD (p. ej. 7 decimales). En la fase 1 es solo informativo |
| `Balance(campaign: u32, holder: BytesN<32>)` | `u64` | Solo si se elige la opción A de §10.7 |

**Funciones nuevas**

| Función | Auth | Descripción |
|---|---|---|
| `create_campaign(id, sponsor, program, budget, point_value, starts_at, ends_at)` | sponsor **y** admin | Alta de la activación |
| `increase_budget(campaign, amount)` | sponsor | Más presupuesto (nunca se puede reducir por debajo de lo emitido) |
| `close_campaign(campaign)` | sponsor o admin | Deja de emitir; los puntos ya emitidos siguen canjeables hasta `ends_at` |
| `credit_points(campaign, items: Vec<(holder, amount)>)` | relayer | Acreditación en lote. Falla si `issued + total > budget` o la campaña no está vigente |
| `spend_points(campaign, holder, amount, voucher: VoucherRequest) -> u64` | relayer (fase 1) / firma del holder (fase 2) | Resta puntos y emite el vale en la misma operación |
| `get_campaign(id)`, `get_balance(campaign, holder)` | — | Lectura |

**Invariantes que el contrato garantiza**
- `issued ≤ budget` siempre.
- `redeemed ≤ issued`.
- Ningún saldo es negativo.
- Los puntos no se pueden transferir: no existe `transfer`.

**Eventos nuevos:** `campaign_created`, `budget_increased`, `points_credited(campaign, total)`, `points_spent(campaign, amount, voucher_id)`. Igual que en v1, los eventos **no incluyen el holder**.

### 10.6 Centralización: qué puede y qué no puede hacer OrbitQuest

El relayer actúa en nombre de los usuarios, y eso es confianza en OrbitQuest. La v2 la acota:

| Riesgo | v1 | v2 fase 1 | v2 fase 2 |
|---|---|---|---|
| Emitir puntos o vales sin límite | Posible | **Imposible**: tope del presupuesto que firmó la marca | Igual |
| Gastar los puntos de un usuario sin su permiso | Posible | Posible (pero queda registrado on-chain) | **Imposible**: hace falta la firma del usuario |
| Llave del relayer filtrada | Daño ilimitado hasta rotarla | Daño acotado al presupuesto restante | Igual + no puede gastar puntos ajenos |

**Fase 2 — firma del usuario sin wallet.** El holder pasa a ser una **llave pública por programa** generada en el celular del usuario (WebCrypto Ed25519). Para gastar puntos o canjear, el celular firma un mensaje y el contrato lo verifica (`ed25519_verify`). El relayer sigue pagando las comisiones, pero ya no puede mover puntos por su cuenta. Costo: hay que resolver la **recuperación** si se pierde el celular (respaldo cifrado con la passkey, o revinculación tras verificar el email; esto último vuelve a depender de OrbitQuest).

### 10.7 Privacidad de los puntos de cada usuario

Las dos opciones sirven para auditar campañas. Difieren en qué queda público:

| | **A. Saldo on-chain por holder** | **B. Solo totales on-chain** |
|---|---|---|
| Qué es público | Saldo e historial de cada holder opaco | Solo totales por campaña |
| Cómo verifica el usuario su saldo | Lo consulta directamente on-chain | Pide a OrbitQuest una prueba merkle contra la raíz diaria |
| Riesgo | El comercio sabe quién estaba en caja a qué hora y puede vincular ese holder con la persona; desde ahí ve todo su historial **en ese programa** | Mínimo |
| Dependencia de OrbitQuest | Baja: el saldo existe aunque OrbitQuest desaparezca | Alta: sin OrbitQuest no hay pruebas |
| Requisito para la fase 2 | Sí (el contrato necesita el saldo para validar la firma) | No es compatible con la fase 2 tal como está descrita |

Mitigaciones si se elige A: acreditar **por lotes cada hora**, holder **distinto por programa**, montos **fijos por misión** (para que el monto no delate la acción), y metadatos genéricos.

### 10.8 Camino a stablecoins (fase posterior)

1. La marca deposita USDC (como token SEP-41 / Stellar Asset Contract) en el contrato, asociado a la campaña. Queda **en garantía**: ni OrbitQuest ni el comercio pueden tocarlo fuera de las reglas.
2. Cada vale canjeado en caja libera `puntos × point_value` desde la garantía **al comercio** que lo entregó.
3. Al cerrar la campaña, el sobrante vuelve a la marca.
4. **El usuario nunca recibe dinero**: recibe puntos y premios.

Por qué así: el dinero solo va de la marca al comercio, que es un pago entre empresas. Si los puntos de los usuarios valieran dinero se acercarían a dinero electrónico, que tiene otra regulación. *(Esto es una orientación de diseño, no asesoría legal: validar con un abogado local antes de activar stablecoins.)*

Diseñar ahora con `point_value` y presupuesto por campaña hace que sumar la garantía y el pago sea un cambio acotado, sin rediseñar.

### 10.9 Preguntas abiertas

1. **¿Quién financia los premios?** ¿La marca paga lo que entrega el comercio (p. ej. Bebidas Andinas paga los 2×1 de Cervecería Sur), o en la mayoría de los casos marca y comercio son el mismo?
2. **Puntos de cada usuario:** ¿opción A (on-chain con holder opaco) u opción B (solo totales)? §10.7.
3. **Firma del usuario:** ¿fase 2 desde el MVP o después del piloto? §10.6.
4. **Alcance de los puntos:** ¿por campaña (cada activación tiene sus puntos; contabilidad exacta) o por programa (el usuario ve "puntos de Cervecería Sur" sin importar qué campaña los dio; más simple para el usuario, pero hay que repartir los canjes entre campañas)?
5. **Puntos + catálogo vs vale directo por misión:** la app OrbitQuest usa puntos y catálogo; el plan original, vale por misión. La v2 adopta **puntos + catálogo**.

### 10.10 Impacto en la app (`orbitquest/app`)

Revisión del 3 dic 2026. El contrato funciona con la app, pero la app necesita estos cambios.

> **Actualización 4 dic 2026:** los puntos 1, 2, 3, 4, 5 y 7 ya están hechos (Stellar en `lib/server/chain.ts`, login por email con código, canje sin firma del usuario, `program_salts`, `lib/chain/programs.ts`). Quedan el modo cajero (6), la verificación NFC (8) y la decisión de la v2 (9).

1. Reescribir `lib/server/chain.ts` con `@stellar/stellar-sdk` y el cliente generado por `stellar contract bindings typescript` (hoy es Solana: `@solana/kit`, `@orbitquest/oq-core`).
2. El usuario ya no firma el canje con Privy: `/api/redeem/prepare` y `/submit` se reemplazan por una llamada del backend vía relayer (hasta la fase 2).
3. `requireUser` exige una wallet Solana de Privy: pasar a login con email OTP o passkey, sin wallet.
4. Agregar `program_salts` (para el holder) y los ids on-chain de vales y campañas al esquema Drizzle.
5. Mapear las marcas `ct`, `cs`, `up` a ids de programa `u32` (hoy apuntan a direcciones Solana en `lib/chain/devnet.json`).
6. Construir el modo cajero: hoy el canje ocurre al tocar "Canjear" y el código es solo visual.
7. `expires_at`, `starts_at` y `ends_at` van en **segundos** Unix; la app usa milisegundos.
8. `/api/missions/[id]/step` acepta pasos sin verificar y no guarda check-ins con contador: sin eso no hay raíz diaria ni auditoría.
9. El saldo y el bono de bienvenida (`points_ledger`) pasan a reflejar los puntos on-chain (opción A) o a alimentar las pruebas merkle (opción B).
