import { existsSync } from 'node:fs';
// Prueba e2e del canje on-chain en devnet (F4) sin Privy: una wallet de prueba
// hace de usuario. El backend arma sync_points + redeem, co-firma (relayer +
// grant), la "wallet" firma, el backend valida, envía y confirma.
// Uso (desde app/): npx tsx scripts/e2e-redeem.mts
// En local lee app/.env; en Render las variables vienen del entorno.
if (existsSync('.env')) process.loadEnvFile('.env');
import {
  generateKeyPair,
  getAddressFromPublicKey,
  getBase64Decoder,
  getBase64EncodedWireTransaction,
  getBase64Encoder,
  getTransactionDecoder,
  partiallySignTransaction,
} from '@solana/kit';
const { buildRedeemTransaction, memberOnChain, submitSignedTransaction } = await import('../lib/server/chain');

const userKeys = await generateKeyPair();
const wallet = await getAddressFromPublicKey(userKeys.publicKey);
console.log('Wallet de prueba', wallet);

const id = crypto.randomUUID();
const built = await buildRedeemTransaction({
  brand: 'ct',
  wallet,
  newTotal: 500n,
  amount: 300n,
  redemptionId: new Uint8Array(Buffer.from(id.replace(/-/g, ''), 'hex')),
});

// Lo que haría Privy signTransaction en el navegador.
const tx = getTransactionDecoder().decode(new Uint8Array(getBase64Encoder().encode(built.transaction)));
const signed = await partiallySignTransaction([userKeys], tx);
const signedB64 = getBase64EncodedWireTransaction(signed);

// Intento de modificar el mensaje: debe rechazarse.
const tampered = getBase64Decoder().decode(new Uint8Array([...getBase64Encoder().encode(signedB64)].map((b, i, a) => (i === a.length - 1 ? b ^ 1 : b))));
await submitSignedTransaction(tampered, built.message, wallet).then(
  () => { throw new Error('Debió rechazar la transacción modificada'); },
  (e: Error) => console.log('Modificada → rechazada:', e.message),
);

const sig = await submitSignedTransaction(signedB64, built.message, wallet);
console.log('Canje confirmado', sig);
const m = await memberOnChain('ct', wallet);
console.log('Member on-chain', { syncedTotal: m.syncedTotal, balance: m.balance });
if (m.syncedTotal !== 500n || m.balance !== 200n) throw new Error('Estado on-chain inesperado');
console.log('OK: synced_total = 500, balance = 200');
