// F4 paso 1-2: reserva el saldo y arma la transacción sync_points + redeem,
// co-firmada por el relayer y el grant. El usuario solo tiene que firmarla.
import { and, eq, sql } from 'drizzle-orm';
import type { Address } from '@solana/kit';
import { REWARDS } from '@/lib/data';
import { buildRedeemTransaction, memberOnChain } from '@/lib/server/chain';
import { db, schema } from '@/lib/server/db';
import { earned, isMember } from '@/lib/server/points';
import { errorResponse, HttpError, requireUser } from '@/lib/server/session';

export async function POST(request: Request) {
  try {
    const user = await requireUser(request);
    const { rewardId } = (await request.json().catch(() => ({}))) as { rewardId?: string };
    const reward = REWARDS.find((r) => r.id === rewardId);
    if (!reward) throw new HttpError(404, 'not_found', 'Premio inexistente');
    if (!(await isMember(user.id, reward.key))) throw new HttpError(403, 'not_member', 'Únete a esta comunidad para canjear');

    // Reserva atómica: con el usuario bloqueado, dos canjes simultáneos no pueden
    // pasar ambos la comprobación de saldo. El mensaje de la transacción se
    // completa después; mientras esté vacío, /submit no acepta nada.
    const id = crypto.randomUUID();
    const code = 'OQ-' + crypto.randomUUID().replace(/-/g, '').slice(0, 4).toUpperCase();
    await db.transaction(async (tx) => {
      await tx.select({ id: schema.users.id }).from(schema.users).where(eq(schema.users.id, user.id)).for('update');
      const [{ balance }] = await tx
        .select({ balance: sql<string>`coalesce(sum(${schema.pointsLedger.delta}), 0)` })
        .from(schema.pointsLedger)
        .where(and(eq(schema.pointsLedger.userId, user.id), eq(schema.pointsLedger.brand, reward.key)));
      const [{ reserved }] = await tx
        .select({ reserved: sql<string>`coalesce(sum(${schema.redemptions.amount}), 0)` })
        .from(schema.redemptions)
        .where(
          and(
            eq(schema.redemptions.userId, user.id),
            eq(schema.redemptions.brand, reward.key),
            eq(schema.redemptions.status, 'pending'),
            sql`${schema.redemptions.createdAt} > now() - interval '2 minutes'`,
          ),
        );
      if (Number(balance) - Number(reserved) < reward.cost) {
        throw new HttpError(409, 'insufficient_balance', 'No te alcanzan los puntos de esta marca');
      }
      await tx.insert(schema.redemptions).values({
        id, userId: user.id, brand: reward.key, rewardId: reward.id, amount: reward.cost, code, message: '',
      });
    });

    try {
      // new_total = todo lo ganado; nunca menor a lo ya sincronizado (NonMonotonicTotal).
      const wallet = user.address as Address;
      const onChain = await memberOnChain(reward.key, wallet);
      const total = BigInt(await earned(user.id, reward.key));
      const newTotal = total > onChain.syncedTotal ? total : onChain.syncedTotal;

      const { transaction, message } = await buildRedeemTransaction({
        brand: reward.key,
        wallet,
        newTotal,
        amount: BigInt(reward.cost),
        redemptionId: new Uint8Array(Buffer.from(id.replace(/-/g, ''), 'hex')),
      });
      await db.update(schema.redemptions).set({ message }).where(eq(schema.redemptions.id, id));
      return Response.json({ redemptionId: id, transaction });
    } catch (e) {
      await db.update(schema.redemptions).set({ status: 'failed' }).where(eq(schema.redemptions.id, id));
      throw e;
    }
  } catch (e) {
    return errorResponse(e);
  }
}
