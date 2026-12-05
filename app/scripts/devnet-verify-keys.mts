// Verifica que las llaves de app/.env coinciden con lo que hay on-chain en devnet:
// authority de cada org, grant vigente del backend y (opcional) grants viejos revocados.
// Uso: npx tsx scripts/devnet-verify-keys.mts [devnet.json anterior]
// En local lee app/.env; en Render las variables vienen del entorno.
if (existsSync('.env')) process.loadEnvFile('.env');
import fs, { existsSync } from 'node:fs';
import { createKeyPairSignerFromBytes, createSolanaRpc, getBase58Encoder, type Address } from '@solana/kit';
import { fetchMaybeIssuerGrant, fetchMaybeOrganization, findGrantPda } from '@orbitquest/oq-core';

const rpc = createSolanaRpc(process.env.RPC_URL ?? 'https://api.devnet.solana.com');
const cur = JSON.parse(fs.readFileSync('lib/chain/devnet.json', 'utf-8'));
const old = process.argv[2] ? JSON.parse(fs.readFileSync(process.argv[2], 'utf-8')) : null;
const key = (n: string) => createKeyPairSignerFromBytes(new Uint8Array(getBase58Encoder().encode(process.env[n]!)));
let ok = true;
const check = (cond: boolean, msg: string) => { console.log(`  ${cond ? '✓' : '✗'} ${msg}`); ok &&= cond; };

const relayer = await key('RELAYER_SECRET_KEY');
check(relayer.address === cur.relayer, `relayer del .env = devnet.json (${relayer.address})`);
for (const [b, d] of Object.entries<any>(cur.brands)) {
  console.log(d.name);
  const auth = await key(`OQ_${b.toUpperCase()}_ORG_AUTHORITY`);
  const grantKey = await key(`OQ_${b.toUpperCase()}_GRANT_KEY`);
  const org = await fetchMaybeOrganization(rpc, d.org as Address);
  check(org.exists && org.data.authority === auth.address, 'authority de la org = llave del .env');
  const [grant] = await findGrantPda({ program: d.program as Address, issuer: grantKey.address });
  const g = await fetchMaybeIssuerGrant(rpc, grant);
  check(g.exists && g.data.revokedAt === 0n, `grant vigente para la llave del .env (${grantKey.address})`);
  const o = old?.brands?.[b];
  if (o && o.grantSigner !== grantKey.address) {
    const og = await fetchMaybeIssuerGrant(rpc, o.grant as Address);
    check(og.exists && og.data.revokedAt !== 0n, `grant anterior revocado (${o.grantSigner})`);
  }
}
console.log(ok ? 'Todo coincide.' : 'Hay diferencias.');
process.exit(ok ? 0 : 1);
