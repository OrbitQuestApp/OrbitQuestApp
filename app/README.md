# OrbitQuest — app (PWA)

Next.js + Postgres (Drizzle). Pantallas portadas de OrbitQuest, sin Solana ni Privy.

## Arranque local

```sh
npm install
cp .env.example .env        # POSTGRES_URL, SESSION_SECRET y JOB_SECRET (openssl rand -hex 32)
npm run db:migrate
npm run dev
```

**Login:** email + código de 6 dígitos. Todavía no hay proveedor de email: en desarrollo el código aparece en la consola del servidor (`[orbitquest] Código de acceso para …`).

## Cómo funciona el canje

1. El usuario canjea puntos por un premio (`POST /api/redeem`): se descuentan los puntos y se crea un vale con código `OQ-XXXXXX`, válido 30 días.
2. El job de emisión (`POST /api/jobs/issue-vouchers`, con `Authorization: Bearer $JOB_SECRET`, pensado para correr cada hora) registra los vales pendientes on-chain en `oq_core`, en lotes de hasta 50 por programa, firmados y pagados por el relayer.
3. Sin `OQ_CORE_ID` y `RELAYER_SECRET_KEY` en `.env`, el job no hace nada y los vales quedan `pending`.

El usuario nunca firma transacciones ni necesita XLM. Las marcas `ct`, `cs`, `up` se mapean a programas on-chain en `lib/chain/programs.ts`.

## Pendiente

- Proveedor de email para los códigos de acceso.
- Modo cajero (escanear el código y llamar a `redeem` on-chain).
- Verificación real de tags NFC (SUN/CMAC) en `/api/missions/[id]/step`.
- Job de raíz diaria (`commit_root`).
