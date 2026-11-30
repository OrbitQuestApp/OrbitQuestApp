# OrbitQuest

**La publicidad convertida en misiones con recompensas inmediatas, sobre Solana.**

Las marcas proponen misiones (visitar una tienda con un toque NFC, una foto, una publicación); los usuarios las completan desde una app web, suman puntos y los canjean por premios en segundos. El usuario entra con su correo, no instala ninguna wallet y nunca necesita SOL.

Proyecto para el hackathon **Solana · Dev3pack**.

## Contrato desplegado

| | Dirección | Red |
|---|---|---|
| Programa `oq_core` | [`5AfmEZvPxQ2cexY7mx71haivJbZvLtHHNEmp9qNn58Me`](https://explorer.solana.com/address/5AfmEZvPxQ2cexY7mx71haivJbZvLtHHNEmp9qNn58Me?cluster=devnet) | devnet |
| Solana Attestation Service (externo) | [`22zoJMtdu4tQc2PzL74ZUT7FrwgB1Udec8DdW4yw4BdG`](https://explorer.solana.com/address/22zoJMtdu4tQc2PzL74ZUT7FrwgB1Udec8DdW4yw4BdG?cluster=devnet) | devnet |

Las direcciones de las organizaciones y programas de demo (Café Tropical, Cervecería Sur, Comunidad UPDS) están en [`app/lib/chain/devnet.json`](app/lib/chain/devnet.json).

## Qué incluye

- **Programa Anchor `oq_core`** (`programs/oq_core`): organizaciones, programas de lealtad, permisos por rol (`IssuerGrant` con cupos y vigencia), hechos verificables (lotes merkle de nivel 1 y atestaciones SAS de nivel 3) y puntos.
- **PWA en Next.js** (`app/`): login con Privy, onboarding, misiones, verificación de presencia, canje por marca, voucher y pasaporte.
- **Backend en Next.js** (`app/app/api`): sesión de Privy, Postgres (Drizzle), y armado y co-firma de las transacciones de canje.
- **Cliente TypeScript** (`clients/js`): generado con Codama desde el IDL, más utilidades para direcciones SAS, nonces y árboles merkle.

### Principios de diseño

- **Los puntos no son tokens.** Son un saldo en una PDA `Member` por programa: no se transfieren ni se comercian, y la emisión total es auditable on-chain. No es DeFi.
- **Nada de datos personales on-chain.** El vínculo usuario ↔ wallet y el email viven solo en Postgres.
- **El usuario solo firma su canje.** El backend arma la transacción y el relayer de OrbitQuest paga fees y rent; el backend solo co-firma transacciones que él mismo construyó.
- **Toda emisión pasa por un grant** con alcance, cupo por periodo y vigencia; los grants se revocan, nunca se cierran.

## Arquitectura

```mermaid
flowchart LR
  subgraph Cliente["Navegador · PWA (Next.js)"]
    UI["Pantallas"] --> STORE["Store React"]
    STORE <--> PSDK["Privy React SDK"]
    PSDK --- EW["Wallet embebida Solana"]
  end
  subgraph Privy["Privy"]
    PAUTH["Login email / Google"]
    JWKS["JWKS"]
    PUSERS["API de usuarios"]
  end
  subgraph Server["Next.js servidor (Render)"]
    API["/api: me · onboarding · missions · redeem"]
    CHAIN["Arma y co-firma transacciones"]
  end
  DB[("Postgres")]
  subgraph Solana["Solana devnet"]
    OQ["oq_core"] -- CPI --> SAS["SAS"]
  end
  PSDK <--> PAUTH
  STORE -- "token de sesión" --> API
  API -- "verifica JWT" --> JWKS
  API -- "primer ingreso" --> PUSERS
  API <--> DB
  API --> CHAIN -- "RPC" --> OQ
  API -- "tx parcialmente firmada" --> STORE
  STORE -- "signTransaction" --> EW
  STORE -- "tx firmada" --> API
```

### Flujo de canje

```mermaid
sequenceDiagram
  autonumber
  actor U as Usuario
  participant App as PWA
  participant W as Wallet Privy
  participant API as API Next
  participant DB as Postgres
  participant S as oq_core (Solana)
  U->>App: Confirmar canje
  App->>API: POST /api/redeem/prepare
  API->>DB: bloquea usuario, valida saldo, reserva
  API->>API: tx sync_points + redeem, firma relayer + grant
  API-->>App: tx parcialmente firmada
  App->>W: signTransaction
  W-->>App: tx firmada
  App->>API: POST /api/redeem/submit
  API->>API: verifica que el mensaje no cambió
  API->>S: sendTransaction
  S-->>API: confirmada
  API->>DB: descuenta puntos
  API-->>App: código OQ-XXXX
```

## Estructura del repo

```
programs/oq_core/     Programa Anchor (Rust) y sus tests (LiteSVM + SAS real)
tests/fixtures/       Binario de SAS (mainnet) para los tests
clients/js/           Cliente TS generado con Codama + helpers
app/                  PWA y backend en Next.js
  app/                Rutas (pantallas y /api)
  components/         Pantallas y componentes de UI
  lib/server/         Sesión, base de datos, puntos y transacciones
  lib/chain/          Direcciones públicas de devnet
  drizzle/            Migraciones de Postgres
  scripts/            Bootstrap de devnet, migraciones, prueba e2e
video/                Guion y scripts del video del pitch
```

## Desarrollo local

Requisitos: Rust 1.89, Anchor CLI 1.2, Solana CLI, Node 24 y una base Postgres.

### Programa

```bash
anchor build
cargo test -p oq_core        # 47 tests: unitarios, por instrucción, merkle e invariantes
```

### Cliente TypeScript

```bash
cd clients/js
npm ci
npm run generate             # regenera src/generated desde target/idl/oq_core.json
```

### App

```bash
cd clients/js && npm ci && cd ../../app
npm ci
cp .env.example .env         # o créalo con las variables de abajo
npm run db:migrate
npm run dev                  # http://localhost:3000
```

Variables de `app/.env`:

| Variable | Para qué |
|---|---|
| `NEXT_PUBLIC_PRIVY_APP_ID` | App de Privy (pública) |
| `PRIVY_APP_SECRET` | Secreto de Privy (solo servidor) |
| `POSTGRES_URL` | Base de datos |
| `RELAYER_SECRET_KEY` | Llave que paga fees y rent |
| `OQ_CT_GRANT_KEY`, `OQ_CS_GRANT_KEY`, `OQ_UP_GRANT_KEY` | Llaves de los grants del backend, una por marca |
| `OQ_*_ORG_AUTHORITY` | Solo para `devnet:bootstrap` |
| `RPC_URL` (opcional) | RPC de Solana; por defecto, devnet público |

En Privy hay que activar el login por email (y Google si se quiere), las wallets embebidas de Solana y agregar el dominio a los orígenes permitidos.

### Scripts de devnet

```bash
npm run devnet:bootstrap     # crea o actualiza las marcas de demo y sus llaves
npx tsx scripts/devnet-verify-keys.mts   # comprueba que las llaves del .env coinciden on-chain
npm run devnet:e2e-redeem    # canje de punta a punta contra devnet
```

`devnet:bootstrap` es idempotente, guarda las llaves nuevas en `app/.env` y deja un respaldo en `~/.config/orbitquest/devnet-keys.env`.

## Despliegue (Render)

Web Service apuntando a este repo, rama `main`, con el Root Directory vacío:

- **Build:** `cd clients/js && npm ci && cd ../../app && npm ci && npm run db:migrate && npm run build`
- **Start:** `cd app && npm start`
- **Variables:** las de la tabla anterior (sin las `OQ_*_ORG_AUTHORITY`) y `NODE_VERSION=24`. No definir `NODE_ENV=production`: el build necesita las dependencias de desarrollo.

## Estado actual

Funciona de punta a punta en devnet: login, onboarding, misiones, canje con firma del usuario y confirmación on-chain. Pendiente para producción:

- Verificación real de misiones: el toque NFC (NTAG 424 DNA con SUN) y las publicaciones hoy se simulan.
- Panel para que las marcas creen sus campañas; hoy el catálogo está en el código.
- Emitir insignias como atestaciones SAS y asistencias en lotes merkle desde la app (el programa ya lo soporta).
- Indexer de eventos, llaves en KMS, multisig de Squads como admin y despliegue en mainnet.
- El bono de bienvenida de puntos es solo para la demo.

## Equipo

- **Roberto Flores** · Fullstack Developer
- **Carolina Beckmann** · Product Manager
