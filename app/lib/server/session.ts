// Sesión del usuario: cookie httpOnly con un JWT firmado (HS256) que lleva su id.
import { eq } from 'drizzle-orm';
import { jwtVerify, SignJWT } from 'jose';
import { unstable_rethrow } from 'next/navigation';
import { db, schema } from './db';
import { env } from './env';

export type SessionUser = { id: string; email: string };

const COOKIE = 'oq_session';
const MAX_AGE = 30 * 24 * 60 * 60; // 30 días, en segundos

export class AuthError extends Error {}

const key = () => new TextEncoder().encode(env.sessionSecret());

function readCookie(request: Request, name: string): string | null {
  const header = request.headers.get('cookie') ?? '';
  for (const part of header.split(';')) {
    const [k, ...v] = part.trim().split('=');
    if (k === name) return decodeURIComponent(v.join('='));
  }
  return null;
}

function cookieHeader(value: string, maxAge: number): string {
  const secure = process.env.NODE_ENV === 'production' ? '; Secure' : '';
  return `${COOKIE}=${value}; Path=/; HttpOnly; SameSite=Lax; Max-Age=${maxAge}${secure}`;
}

/** Cabecera Set-Cookie que abre la sesión de `userId`. */
export async function sessionCookie(userId: string): Promise<string> {
  const jwt = await new SignJWT({})
    .setProtectedHeader({ alg: 'HS256' })
    .setSubject(userId)
    .setIssuedAt()
    .setExpirationTime(`${MAX_AGE}s`)
    .sign(key());
  return cookieHeader(jwt, MAX_AGE);
}

/** Cabecera Set-Cookie que cierra la sesión. */
export const clearSessionCookie = () => cookieHeader('', 0);

export async function requireUser(request: Request): Promise<SessionUser> {
  const token = readCookie(request, COOKIE);
  if (!token) throw new AuthError('No hay sesión');
  let userId: string;
  try {
    const { payload } = await jwtVerify(token, key(), { algorithms: ['HS256'] });
    if (typeof payload.sub !== 'string') throw new AuthError('Sesión inválida');
    userId = payload.sub;
  } catch {
    throw new AuthError('Sesión inválida o vencida');
  }
  const [user] = await db
    .select({ id: schema.users.id, email: schema.users.email })
    .from(schema.users)
    .where(eq(schema.users.id, userId))
    .limit(1);
  if (!user) throw new AuthError('La cuenta no existe');
  return user;
}

/** Respuesta JSON de error uniforme para las rutas /api. */
export function errorResponse(e: unknown): Response {
  // Señales internas de Next (p. ej. salir del prerender al leer headers) no son errores nuestros.
  unstable_rethrow(e);
  if (e instanceof AuthError) return Response.json({ error: 'unauthorized', message: e.message }, { status: 401 });
  if (e instanceof HttpError) return Response.json({ error: e.code, message: e.message }, { status: e.status });
  console.error(e);
  return Response.json({ error: 'internal', message: 'Error interno' }, { status: 500 });
}

export class HttpError extends Error {
  constructor(public status: number, public code: string, message: string) {
    super(message);
  }
}
