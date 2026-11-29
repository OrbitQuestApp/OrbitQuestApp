// Lado on-chain del backend: arma y co-firma las transacciones (relayer = fee
// payer, D8) y envía las que el usuario firmó. Solo co-firma mensajes que él armó.
import {
  appendTransactionMessageInstructions,
  createKeyPairSignerFromBytes,
  createNoopSigner,
  createSolanaRpc,
  createTransactionMessage,
  getBase58Encoder,
  getBase64Decoder,
  getBase64EncodedWireTransaction,
  getBase64Encoder,
  getPublicKeyFromAddress,
  getTransactionDecoder,
  partiallySignTransactionMessageWithSigners,
  pipe,
  setTransactionMessageFeePayerSigner,
  setTransactionMessageLifetimeUsingBlockhash,
  verifySignature,
  type Address,
  type Base64EncodedWireTransaction,
  type KeyPairSigner,
  type Signature,
} from '@solana/kit';
import { getRedeemInstructionAsync, getSyncPointsInstructionAsync, fetchMaybeMember, findMemberPda } from '@orbitquest/oq-core';
import devnet from '@/lib/chain/devnet.json';
import type { BrandKey } from '@/lib/data';
import { env } from './env';

export const rpc = createSolanaRpc(env.rpcUrl());
const b58 = getBase58Encoder();
const b64 = { enc: getBase64Encoder(), dec: getBase64Decoder() };

const signerCache = new Map<string, Promise<KeyPairSigner>>();
function signerFromEnv(secret: string): Promise<KeyPairSigner> {
  let s = signerCache.get(secret);
  if (!s) {
    s = createKeyPairSignerFromBytes(new Uint8Array(b58.encode(secret)));
    signerCache.set(secret, s);
  }
  return s;
}

export function brandChain(brand: BrandKey) {
  const b = devnet.brands[brand];
  if (!b) throw new Error(`La marca ${brand} no está en lib/chain/devnet.json`);
  return { org: b.org as Address, program: b.program as Address };
}

/** synced_total y saldo on-chain del miembro (0 si todavía no existe la cuenta). */
export async function memberOnChain(brand: BrandKey, wallet: Address) {
  const { program } = brandChain(brand);
  const [member] = await findMemberPda({ program, wallet });
  const m = await fetchMaybeMember(rpc, member);
  return m.exists ? { syncedTotal: m.data.syncedTotal, balance: m.data.balance } : { syncedTotal: 0n, balance: 0n };
}

/**
 * F4: una sola transacción con sync_points(new_total) + redeem(amount).
 * La firman el relayer (fee payer) y la llave del grant; falta la firma del usuario.
 */
export async function buildRedeemTransaction(args: {
  brand: BrandKey;
  wallet: Address;
  newTotal: bigint;
  amount: bigint;
  redemptionId: Uint8Array;
}) {
  const { org, program } = brandChain(args.brand);
  const relayer = await signerFromEnv(env.relayerSecret());
  const grantKey = await signerFromEnv(env.grantSecret(args.brand));
  const user = createNoopSigner(args.wallet);

  const sync = await getSyncPointsInstructionAsync({
    org, program, issuer: grantKey, payer: relayer, wallet: args.wallet, newTotal: args.newTotal,
  });
  const redeem = await getRedeemInstructionAsync({
    org, program, wallet: user, amount: args.amount, redemptionId: args.redemptionId,
  });

  const { value: blockhash } = await rpc.getLatestBlockhash({ commitment: 'confirmed' }).send();
  const message = pipe(
    createTransactionMessage({ version: 0 }),
    (m) => setTransactionMessageFeePayerSigner(relayer, m),
    (m) => setTransactionMessageLifetimeUsingBlockhash(blockhash, m),
    (m) => appendTransactionMessageInstructions([sync, redeem], m),
  );
  const tx = await partiallySignTransactionMessageWithSigners(message);
  return {
    transaction: getBase64EncodedWireTransaction(tx) as string,
    message: b64.dec.decode(tx.messageBytes),
  };
}

/**
 * Recibe la transacción firmada por el usuario. Verifica que el mensaje sea
 * exactamente el que armó el backend y que la firma del usuario sea válida,
 * y la envía. Devuelve la firma de la transacción.
 */
export async function submitSignedTransaction(signedB64: string, expectedMessageB64: string, wallet: Address): Promise<Signature> {
  const tx = getTransactionDecoder().decode(new Uint8Array(b64.enc.encode(signedB64)));
  if (b64.dec.decode(tx.messageBytes) !== expectedMessageB64) throw new Error('La transacción fue modificada');
  const sig = tx.signatures[wallet];
  if (!sig) throw new Error('Falta la firma del usuario');
  const ok = await verifySignature(await getPublicKeyFromAddress(wallet), sig, tx.messageBytes);
  if (!ok) throw new Error('Firma del usuario inválida');

  const signature = await rpc
    .sendTransaction(signedB64 as Base64EncodedWireTransaction, { encoding: 'base64', preflightCommitment: 'confirmed' })
    .send();
  await waitForConfirmation(signature);
  return signature;
}

async function waitForConfirmation(signature: Signature, timeoutMs = 45_000) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    const { value } = await rpc.getSignatureStatuses([signature]).send();
    const st = value[0];
    if (st?.err) throw new Error(`La transacción falló on-chain: ${JSON.stringify(st.err)}`);
    if (st && (st.confirmationStatus === 'confirmed' || st.confirmationStatus === 'finalized')) return;
    await new Promise((r) => setTimeout(r, 1000));
  }
  throw new Error('La transacción no se confirmó a tiempo');
}
