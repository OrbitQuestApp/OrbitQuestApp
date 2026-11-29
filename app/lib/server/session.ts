// Usuario autenticado de cada request: valida el token de Privy y crea el
// usuario + su wallet (D30: una sola) la primera vez.
import { eq } from 'drizzle-orm';
import { unstable_rethrow } from 'next/navigation';
import { db, schema } from './db';
import { AuthError, fetchPrivyUser, verifyAccessToken } from './privy';

export type SessionUser = { id: string; email: string | null; address: string };

export class WalletPendingError extends Error {}

export async function requireUser(request: Request): Promise<SessionUser> {
  const header = request.headers.get('authorization') ?? '';
  const token = header.startsWith('Bearer ') ? header.slice(7) : '';
  if (!token) throw new AuthError('Falta el token de sesión');
  const privyUserId = await verifyAccessToken(token);

  const [row] = await db
    .select({ id: schema.users.id, email: schema.users.email, address: schema.userWallets.address })
    .from(schema.users)
    .innerJoin(schema.userWallets, eq(schema.userWallets.userId, schema.users.id))
    .where(eq(schema.users.privyUserId, privyUserId))
    .limit(1);
  if (row) return row;

  // Primer ingreso (F2): la wallet la crea Privy en el login; se lee de su API.
  const pu = await fetchPrivyUser(privyUserId);
  if (!pu.solanaWallet) throw new WalletPendingError('La wallet del usuario todavía se está creando');

  return db.transaction(async (tx) => {
    const [user] = await tx
      .insert(schema.users)
      .values({ privyUserId, email: pu.email })
      .onConflictDoUpdate({ target: schema.users.privyUserId, set: { email: pu.email } })
      .returning();
    await tx
      .insert(schema.userWallets)
      .values({ userId: user.id, privyUserId, address: pu.solanaWallet! })
      .onConflictDoNothing();
    return { id: user.id, email: user.email, address: pu.solanaWallet! };
  });
}

/** Respuesta JSON de error uniforme para las rutas /api. */
export function errorResponse(e: unknown): Response {
  // Señales internas de Next (p. ej. salir del prerender al leer headers) no son errores nuestros.
  unstable_rethrow(e);
  if (e instanceof AuthError) return Response.json({ error: 'unauthorized', message: e.message }, { status: 401 });
  if (e instanceof WalletPendingError) return Response.json({ error: 'wallet_pending', message: e.message }, { status: 409 });
  if (e instanceof HttpError) return Response.json({ error: e.code, message: e.message }, { status: e.status });
  console.error(e);
  return Response.json({ error: 'internal', message: 'Error interno' }, { status: 500 });
}

export class HttpError extends Error {
  constructor(public status: number, public code: string, message: string) {
    super(message);
  }
}
