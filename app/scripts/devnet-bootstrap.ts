/**
 * Crea en devnet las organizaciones de demo del prototipo (Café Tropical,
 * Cervecería Sur, Comunidad UPDS): org, programa (+ credential SAS), schemas,
 * status list y un grant del backend por programa.
 *
 * Idempotente: reutiliza las llaves que ya estén en app/.env, solo genera las
 * que faltan, y salta las cuentas que ya existen on-chain.
 *
 * - Datos públicos (direcciones, ids) → app/lib/chain/devnet.json
 * - Llaves secretas → se agregan a app/.env (ignorado por git)
 *
 * Uso: npx tsx scripts/devnet-bootstrap.ts   (desde app/)
 */
import { generateKeyPairSync, randomUUID } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import {
  appendTransactionMessageInstructions,
  assertIsTransactionWithBlockhashLifetime,
  createKeyPairSignerFromBytes,
  createSolanaRpc,
  createSolanaRpcSubscriptions,
  createTransactionMessage,
  getBase58Decoder,
  getBase58Encoder,
  getSignatureFromTransaction,
  lamports,
  pipe,
  sendAndConfirmTransactionFactory,
  setTransactionMessageFeePayerSigner,
  setTransactionMessageLifetimeUsingBlockhash,
  signTransactionMessageWithSigners,
  type Instruction,
  type KeyPairSigner,
} from '@solana/kit';
import { getTransferSolInstruction } from '@solana-program/system';
import {
  fetchMaybeConfig,
  fetchMaybeIssuerGrant,
  fetchMaybeOrganization,
  fetchMaybeProgramState,
  fetchMaybeSchemaConfig,
  fetchMaybeStatusList,
  findConfigPda,
  findCreateGrantGrantPda,
  findOrgPda,
  findProgramPda,
  getAddSchemaInstructionAsync,
  getCreateGrantInstructionAsync,
  getCreateOrgInstructionAsync,
  getCreateProgramInstructionAsync,
  getCreateStatusListInstructionAsync,
  getRevokeGrantInstruction,
  getSetOrgAuthorityInstructionAsync,
  findSasCredentialPda,
  findSasSchemaPda,
  findSchemaConfigPda,
  findStatusListPda,
} from '@orbitquest/oq-core';

const APP_DIR = process.cwd(); // correr desde app/
const ENV_FILE = path.join(APP_DIR, '.env');
const OUT_FILE = path.join(APP_DIR, 'lib', 'chain', 'devnet.json');
const BACKUP_DIR = path.join(os.homedir(), '.config', 'orbitquest');
const BACKUP_FILE = path.join(BACKUP_DIR, 'devnet-keys.env');
const RPC_URL = process.env.RPC_URL ?? 'https://api.devnet.solana.com';

const rpc = createSolanaRpc(RPC_URL);
const sendAndConfirm = sendAndConfirmTransactionFactory({
  rpc,
  rpcSubscriptions: createSolanaRpcSubscriptions(RPC_URL.replace(/^http/, 'ws')),
});
const b58 = { enc: getBase58Encoder(), dec: getBase58Decoder() };

// ------------------------------------------------------------------ marcas de demo
const BRANDS = [
  { key: 'ct', name: 'Café Tropical', kind: 0 },
  { key: 'cs', name: 'Cervecería Sur', kind: 3 },
  { key: 'up', name: 'Comunidad UPDS', kind: 1 },
] as const;

const SCHEMAS = [
  { index: 0, level: 1, label: 'Visita a estación', revocable: true },
  { index: 1, level: 3, label: 'Insignia', revocable: true },
] as const;

// ------------------------------------------------------------------ .env
function readEnv(): Map<string, string> {
  const m = new Map<string, string>();
  if (!fs.existsSync(ENV_FILE)) return m;
  for (const line of fs.readFileSync(ENV_FILE, 'utf-8').split('\n')) {
    const i = line.indexOf('=');
    if (i > 0 && !line.trimStart().startsWith('#')) m.set(line.slice(0, i).trim(), line.slice(i + 1).trim());
  }
  return m;
}

const env = readEnv();
const newEnv: [string, string][] = [];

/** 64 bytes (seed + pubkey) de una llave ed25519 nueva, extraíble. */
function newSecret(): Uint8Array {
  const { privateKey, publicKey } = generateKeyPairSync('ed25519');
  const seed = privateKey.export({ format: 'der', type: 'pkcs8' }).subarray(-32);
  const pub = publicKey.export({ format: 'der', type: 'spki' }).subarray(-32);
  return new Uint8Array([...seed, ...pub]);
}

async function envKey(name: string): Promise<KeyPairSigner> {
  let secret = env.get(name);
  if (!secret) {
    secret = b58.dec.decode(newSecret());
    env.set(name, secret);
    newEnv.push([name, secret]);
  }
  return createKeyPairSignerFromBytes(new Uint8Array(b58.enc.encode(secret)));
}

function flushEnv() {
  if (newEnv.length === 0) return;
  const block =
    '\n\n# --- Llaves de devnet generadas por scripts/devnet-bootstrap.ts (NO usar en mainnet) ---\n' +
    newEnv.map(([k, v]) => `${k}=${v}`).join('\n') +
    '\n';
  fs.appendFileSync(ENV_FILE, block);
  console.log(`  + ${newEnv.length} llaves nuevas agregadas a app/.env`);
  // Respaldo fuera del repo: si se pierde app/.env, las llaves siguen aquí.
  fs.mkdirSync(BACKUP_DIR, { recursive: true, mode: 0o700 });
  fs.appendFileSync(BACKUP_FILE, `# ${new Date().toISOString()}` + block, { mode: 0o600 });
  console.log(`  + respaldo en ${BACKUP_FILE}`);
}

// ------------------------------------------------------------------ envío
async function send(feePayer: KeyPairSigner, instructions: Instruction[], label: string) {
  const { value: blockhash } = await rpc.getLatestBlockhash().send();
  const msg = pipe(
    createTransactionMessage({ version: 0 }),
    (m) => setTransactionMessageFeePayerSigner(feePayer, m),
    (m) => setTransactionMessageLifetimeUsingBlockhash(blockhash, m),
    (m) => appendTransactionMessageInstructions(instructions, m),
  );
  const tx = await signTransactionMessageWithSigners(msg);
  assertIsTransactionWithBlockhashLifetime(tx);
  await sendAndConfirm(tx, { commitment: 'confirmed' });
  console.log(`  ✓ ${label} · ${getSignatureFromTransaction(tx)}`);
}

const uuidBytes = () => new Uint8Array(Buffer.from(randomUUID().replace(/-/g, ''), 'hex'));
const hex = (b: Uint8Array) => Buffer.from(b).toString('hex');
const unhex = (s: string) => new Uint8Array(Buffer.from(s, 'hex'));

// ------------------------------------------------------------------ main
type Out = {
  cluster: 'devnet';
  programId: string;
  config: string;
  admin: string;
  relayer: string;
  brands: Record<
    string,
    {
      name: string;
      orgId: string;
      org: string;
      orgAuthority: string;
      progId: string;
      program: string;
      sasCredential: string;
      statusList: string;
      grantSigner: string;
      grant: string;
      schemas: { index: number; level: number; label: string; address: string; sasSchema: string | null }[];
    }
  >;
};

async function main() {
  const prev: Partial<Out> = fs.existsSync(OUT_FILE) ? JSON.parse(fs.readFileSync(OUT_FILE, 'utf-8')) : {};
  const deployer = await createKeyPairSignerFromBytes(
    new Uint8Array(JSON.parse(fs.readFileSync(path.join(os.homedir(), '.config/solana/id.json'), 'utf-8'))),
  );
  const relayer = await envKey('RELAYER_SECRET_KEY');

  const [configPda] = await findConfigPda();
  const config = await fetchMaybeConfig(rpc, configPda);
  if (!config.exists) throw new Error('Config no existe: corre init_config primero');
  if (config.data.admin !== deployer.address) throw new Error(`El admin es ${config.data.admin}, no la keypair de la CLI`);

  // Fondear el relayer (paga fees y rent, D8).
  const { value: relayerBal } = await rpc.getBalance(relayer.address).send();
  console.log(`Relayer ${relayer.address} · ${Number(relayerBal) / 1e9} SOL`);
  if (relayerBal < 200_000_000n) {
    await send(
      deployer,
      [getTransferSolInstruction({ source: deployer, destination: relayer.address, amount: lamports(500_000_000n) })],
      'fondear relayer con 0.5 SOL',
    );
  }

  const out: Out = {
    cluster: 'devnet',
    programId: '5AfmEZvPxQ2cexY7mx71haivJbZvLtHHNEmp9qNn58Me',
    config: configPda,
    admin: deployer.address,
    relayer: relayer.address,
    brands: {},
  };

  const now = BigInt(Math.floor(Date.now() / 1000));

  for (const b of BRANDS) {
    console.log(`\n${b.name}`);
    const K = b.key.toUpperCase();
    const orgAuth = await envKey(`OQ_${K}_ORG_AUTHORITY`);
    const grantKey = await envKey(`OQ_${K}_GRANT_KEY`);
    const prevB = prev.brands?.[b.key];
    const orgIdBytes = prevB ? unhex(prevB.orgId) : uuidBytes();
    const progIdBytes = prevB ? unhex(prevB.progId) : uuidBytes();

    // Org
    const [org] = await findOrgPda({ orgId: orgIdBytes });
    const orgAcc = await fetchMaybeOrganization(rpc, org);
    if (!orgAcc.exists) {
      const ix = await getCreateOrgInstructionAsync({ admin: deployer, payer: relayer, orgId: orgIdBytes, authority: orgAuth.address });
      await send(relayer, [ix], 'create_org');
    } else if (orgAcc.data.authority !== orgAuth.address) {
      // Recuperación: la llave de la org no coincide (p. ej. se perdió el .env).
      // El admin de Config puede reasignarla (set_org_authority, D17).
      const ix = await getSetOrgAuthorityInstructionAsync({ org, signer: deployer, new: orgAuth.address });
      await send(relayer, [ix], `set_org_authority → ${orgAuth.address}`);
    } else console.log('  · org ya existe');

    // Programa + credential SAS
    const [program] = await findProgramPda({ org, progId: progIdBytes });
    if (!(await fetchMaybeProgramState(rpc, program)).exists) {
      const ix = await getCreateProgramInstructionAsync({
        org, authority: orgAuth, payer: relayer, progId: progIdBytes,
        kind: b.kind, minIdentityLevel: 0, pointsEnabled: true, expiryMode: 1, expiryDays: 180, funding: 1,
      });
      await send(relayer, [ix], 'create_program');
    } else console.log('  · programa ya existe');
    const [sasCredential] = await findSasCredentialPda(program);

    // Schemas
    const schemasOut: Out['brands'][string]['schemas'] = [];
    for (const s of SCHEMAS) {
      const [schema] = await findSchemaConfigPda(program, s.index);
      const sasSchema = s.level === 3 ? (await findSasSchemaPda(sasCredential, s.index))[0] : null;
      if (!(await fetchMaybeSchemaConfig(rpc, schema)).exists) {
        const ix = await getAddSchemaInstructionAsync({
          org, program, authority: orgAuth, payer: relayer, schema, sasCredential,
          sasSchema: sasSchema ?? undefined,
          index: s.index, anchorLevel: s.level, expirySecs: 0n, revocable: s.revocable,
          sasSchemaArgs: s.level === 3 ? { description: `${b.name} · ${s.label}`, layout: new Uint8Array([0]), fieldNames: ['nivel'] } : null,
        });
        await send(relayer, [ix], `add_schema ${s.index} (nivel ${s.level})`);
      } else console.log(`  · schema ${s.index} ya existe`);
      schemasOut.push({ index: s.index, level: s.level, label: s.label, address: schema, sasSchema });
    }

    // Status list 0 (para el schema de nivel 1)
    const [statusList] = await findStatusListPda({ program, statusListIndex: 0 });
    if (!(await fetchMaybeStatusList(rpc, statusList)).exists) {
      const ix = await getCreateStatusListInstructionAsync({ org, program, authority: orgAuth, payer: relayer, listIndex: 0 });
      await send(relayer, [ix], 'create_status_list 0');
    } else console.log('  · status list ya existe');

    // Grant del backend (puntos + hechos de ambos schemas)
    const [grant] = await findCreateGrantGrantPda({ program, signer: grantKey.address });
    if (!(await fetchMaybeIssuerGrant(rpc, grant)).exists) {
      const ix = await getCreateGrantInstructionAsync({
        org, program, authority: orgAuth, payer: relayer, signer: grantKey.address,
        schemasBitmask: 0b11n, factsCapPerPeriod: 10_000, pointsAllowed: true,
        maxPointsPerSync: 10_000n, pointsCapPerPeriod: 1_000_000n, periodSecs: 86_400,
        validFrom: now - 60n, validUntil: now + 365n * 86_400n, eventId: new Uint8Array(16), canRevoke: true,
      });
      await send(relayer, [ix], 'create_grant');
    } else console.log('  · grant ya existe');

    // Si había un grant con otra llave (perdida), se revoca: nadie más debe poder usarlo.
    if (prevB && prevB.grantSigner !== grantKey.address) {
      const old = await fetchMaybeIssuerGrant(rpc, prevB.grant as typeof grant);
      if (old.exists && old.data.revokedAt === 0n) {
        const ix = getRevokeGrantInstruction({ org, program, authority: orgAuth, grant: prevB.grant as typeof grant });
        await send(relayer, [ix], `revoke_grant (llave anterior ${prevB.grantSigner})`);
      }
    }

    out.brands[b.key] = {
      name: b.name, orgId: hex(orgIdBytes), org, orgAuthority: orgAuth.address, progId: hex(progIdBytes), program,
      sasCredential, statusList, grantSigner: grantKey.address, grant, schemas: schemasOut,
    };
    // Guardar después de cada marca: si algo falla, el siguiente intento reutiliza los ids.
    flushEnv();
    newEnv.length = 0;
    fs.mkdirSync(path.dirname(OUT_FILE), { recursive: true });
    fs.writeFileSync(OUT_FILE, JSON.stringify({ ...prev, ...out, brands: { ...prev.brands, ...out.brands } }, null, 2) + '\n');
  }

  const { value: left } = await rpc.getBalance(relayer.address).send();
  console.log(`\nListo. Relayer con ${Number(left) / 1e9} SOL. Datos públicos en lib/chain/devnet.json`);
}

main().catch((e) => {
  flushEnv();
  console.error(e);
  process.exit(1);
});
