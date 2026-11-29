// Verificación de tokens de Privy y lectura del usuario, sin @privy-io/node
// (mismo algoritmo que ese SDK: JWT ES256, issuer privy.io, audience = app id,
// llaves públicas en /v1/apps/{appId}/jwks.json).
import { createRemoteJWKSet, jwtVerify } from 'jose';
import { env } from './env';

const API = 'https://api.privy.io';
let jwks: ReturnType<typeof createRemoteJWKSet> | null = null;

export class AuthError extends Error {}

/** Devuelve el id de usuario de Privy (`did:privy:…`) si el access token es válido. */
export async function verifyAccessToken(token: string): Promise<string> {
  const appId = env.privyAppId();
  jwks ??= createRemoteJWKSet(new URL(`${API}/v1/apps/${appId}/jwks.json`), {
    cacheMaxAge: 60 * 60 * 1000,
    cooldownDuration: 10 * 60 * 1000,
  });
  try {
    const { payload } = await jwtVerify(token, jwks, { algorithms: ['ES256'], issuer: 'privy.io', audience: appId });
    if (typeof payload.sub !== 'string') throw new AuthError('Token sin sujeto');
    return payload.sub;
  } catch (e) {
    throw e instanceof AuthError ? e : new AuthError('Token inválido o vencido');
  }
}

type PrivyLinkedAccount = {
  type: string;
  address?: string;
  email?: string;
  chain_type?: string;
  connector_type?: string;
  wallet_client_type?: string;
  wallet_index?: number;
};

export type PrivyUser = { id: string; email: string | null; solanaWallet: string | null };

/** Lee el usuario en la API de Privy (auth Basic app_id:app_secret). */
export async function fetchPrivyUser(privyUserId: string): Promise<PrivyUser> {
  const appId = env.privyAppId();
  const auth = Buffer.from(`${appId}:${env.privyAppSecret()}`).toString('base64');
  const res = await fetch(`${API}/v1/users/${encodeURIComponent(privyUserId)}`, {
    headers: { Authorization: `Basic ${auth}`, 'privy-app-id': appId },
    cache: 'no-store',
  });
  if (!res.ok) throw new Error(`Privy respondió ${res.status} al leer el usuario`);
  const user = (await res.json()) as { id: string; linked_accounts: PrivyLinkedAccount[] };
  const wallet = user.linked_accounts
    .filter((a) => a.type === 'wallet' && a.chain_type === 'solana' && a.connector_type === 'embedded')
    .sort((a, b) => (a.wallet_index ?? 0) - (b.wallet_index ?? 0))[0];
  const email =
    user.linked_accounts.find((a) => a.type === 'email')?.address ??
    user.linked_accounts.find((a) => a.type === 'google_oauth')?.email ??
    null;
  return { id: user.id, email, solanaWallet: wallet?.address ?? null };
}
