// Login por código de un solo uso enviado al email.
// Todavía no hay proveedor de email: en desarrollo el código se imprime en la
// consola del servidor; en producción falla hasta configurar uno.
import { createHash, randomInt, timingSafeEqual } from 'node:crypto';
import { and, desc, eq, gt, isNull } from 'drizzle-orm';
import { db, schema } from './db';
import { HttpError } from './session';

const TTL_MS = 10 * 60 * 1000;
const RESEND_MS = 30 * 1000;
const MAX_ATTEMPTS = 5;

const hash = (email: string, code: string) => createHash('sha256').update(`${email}:${code}`).digest('hex');

export function normalizeEmail(raw: unknown): string {
  const email = typeof raw === 'string' ? raw.trim().toLowerCase() : '';
  if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email) || email.length > 254) {
    throw new HttpError(400, 'bad_email', 'Escribe un email válido');
  }
  return email;
}

export async function sendCode(email: string): Promise<void> {
  const [last] = await db
    .select({ createdAt: schema.loginCodes.createdAt })
    .from(schema.loginCodes)
    .where(eq(schema.loginCodes.email, email))
    .orderBy(desc(schema.loginCodes.createdAt))
    .limit(1);
  if (last && Date.now() - last.createdAt.getTime() < RESEND_MS) {
    throw new HttpError(429, 'too_soon', 'Espera unos segundos antes de pedir otro código');
  }

  const code = String(randomInt(0, 1_000_000)).padStart(6, '0');
  await db.insert(schema.loginCodes).values({ email, codeHash: hash(email, code), expiresAt: new Date(Date.now() + TTL_MS) });

  if (process.env.NODE_ENV === 'production') {
    throw new HttpError(503, 'no_email_provider', 'El envío de emails todavía no está configurado');
  }
  console.info(`[orbitquest] Código de acceso para ${email}: ${code}`);
}

/** Valida el código y devuelve el id del usuario (lo crea la primera vez). */
export async function verifyCode(email: string, rawCode: unknown): Promise<string> {
  const code = typeof rawCode === 'string' ? rawCode.replace(/\D/g, '') : '';
  if (code.length !== 6) throw new HttpError(400, 'bad_code', 'El código tiene 6 dígitos');

  return db.transaction(async (tx) => {
    const [row] = await tx
      .select()
      .from(schema.loginCodes)
      .where(and(eq(schema.loginCodes.email, email), isNull(schema.loginCodes.usedAt), gt(schema.loginCodes.expiresAt, new Date())))
      .orderBy(desc(schema.loginCodes.createdAt))
      .limit(1)
      .for('update');
    if (!row || row.attempts >= MAX_ATTEMPTS) throw new HttpError(400, 'code_expired', 'El código venció. Pide uno nuevo');

    const ok = timingSafeEqual(Buffer.from(row.codeHash, 'hex'), Buffer.from(hash(email, code), 'hex'));
    if (!ok) {
      await tx.update(schema.loginCodes).set({ attempts: row.attempts + 1 }).where(eq(schema.loginCodes.id, row.id));
      throw new HttpError(400, 'bad_code', 'Código incorrecto');
    }
    await tx.update(schema.loginCodes).set({ usedAt: new Date() }).where(eq(schema.loginCodes.id, row.id));

    const [user] = await tx
      .insert(schema.users)
      .values({ email })
      .onConflictDoUpdate({ target: schema.users.email, set: { email } })
      .returning({ id: schema.users.id });
    return user.id;
  });
}
