// Utilidades para scripts contra devnet con @solana/kit + el cliente Codama.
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
  getSignatureFromTransaction,
  pipe,
  sendAndConfirmTransactionFactory,
  setTransactionMessageFeePayerSigner,
  setTransactionMessageLifetimeUsingBlockhash,
  signTransactionMessageWithSigners,
  type Instruction,
  type KeyPairSigner,
} from '@solana/kit';

export const RPC_URL = process.env.RPC_URL ?? 'https://api.devnet.solana.com';
export const WS_URL = RPC_URL.replace(/^http/, 'ws');
export const rpc = createSolanaRpc(RPC_URL);
const rpcSubscriptions = createSolanaRpcSubscriptions(WS_URL);
const sendAndConfirm = sendAndConfirmTransactionFactory({ rpc, rpcSubscriptions });

/** Lee una keypair en formato JSON de la CLI de Solana (por defecto ~/.config/solana/id.json). */
export async function loadKeypair(file = path.join(os.homedir(), '.config/solana/id.json')): Promise<KeyPairSigner> {
  const bytes = new Uint8Array(JSON.parse(fs.readFileSync(file, 'utf-8')));
  return createKeyPairSignerFromBytes(bytes);
}

/** Firma con el fee payer (y los signers que lleven las instrucciones) y envía. */
export async function send(feePayer: KeyPairSigner, instructions: Instruction[]): Promise<string> {
  const { value: blockhash } = await rpc.getLatestBlockhash().send();
  const message = pipe(
    createTransactionMessage({ version: 0 }),
    (m) => setTransactionMessageFeePayerSigner(feePayer, m),
    (m) => setTransactionMessageLifetimeUsingBlockhash(blockhash, m),
    (m) => appendTransactionMessageInstructions(instructions, m),
  );
  const tx = await signTransactionMessageWithSigners(message);
  assertIsTransactionWithBlockhashLifetime(tx);
  await sendAndConfirm(tx, { commitment: 'confirmed' });
  return getSignatureFromTransaction(tx);
}
