// Canje de puntos por un premio: descuenta los puntos y crea el vale, todo en
// una transacción de Postgres. El vale se registra on-chain después, en el
// job de emisión por lotes.
import { randomBytes } from 'node:crypto';
import { and, eq, sql } from 'drizzle-orm';
import { REWARDS } from '@/lib/data';
import { db, schema } from '@/lib/server/db';
import { balances, isMember } from '@/lib/server/points';
import { errorResponse, HttpError, requireUser } from '@/lib/server/session';

/** Vigencia del vale. */
const VALID_DAYS = 30;
/** Sin 0/O ni 1/I, para dictarlo en caja sin confusiones. */
const ALPHABET = 'ABCDEFGHJKLMNPQRSTUVWXYZ23456789';
const newCode = () => 'OQ-' + Array.from(randomBytes(6), (b) => ALPHABET[b % ALPHABET.length]).join('');

export async function POST(request: Request) {
  try {
    const user = await requireUser(request);
    const { rewardId } = (await request.json().catch(() => ({}))) as { rewardId?: string };
    const reward = REWARDS.find((r) => r.id === rewardId);
    if (!reward) throw new HttpError(404, 'not_found', 'Premio inexistente');
    if (!(await isMember(user.id, reward.key))) throw new HttpError(403, 'not_member', 'Únete a esta comunidad para canjear');

    const voucher = await db.transaction(async (tx) => {
      // Con el usuario bloqueado, dos canjes simultáneos no pueden gastar el mismo saldo.
      await tx.select({ id: schema.users.id }).from(schema.users).where(eq(schema.users.id, user.id)).for('update');
      const [{ balance }] = await tx
        .select({ balance: sql<string>`coalesce(sum(${schema.pointsLedger.delta}), 0)` })
        .from(schema.pointsLedger)
        .where(and(eq(schema.pointsLedger.userId, user.id), eq(schema.pointsLedger.brand, reward.key)));
      if (Number(balance) < reward.cost) throw new HttpError(409, 'insufficient_balance', 'No te alcanzan los puntos de esta marca');

      const [v] = await tx
        .insert(schema.vouchers)
        .values({
          userId: user.id,
          brand: reward.key,
          rewardId: reward.id,
          cost: reward.cost,
          code: newCode(),
          expiresAt: new Date(Date.now() + VALID_DAYS * 24 * 60 * 60 * 1000),
        })
        .returning();
      await tx.insert(schema.pointsLedger).values({ userId: user.id, brand: reward.key, delta: -reward.cost, reason: 'redeem', ref: v.id });
      return v;
    });

    const left = (await balances(user.id))[reward.key];
    return Response.json({ code: voucher.code, rewardId: voucher.rewardId, left, expiresAt: voucher.expiresAt.toISOString() });
  } catch (e) {
    return errorResponse(e);
  }
}
