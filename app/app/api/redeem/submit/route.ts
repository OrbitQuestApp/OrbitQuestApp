// F4 paso 3-4: recibe la transacción firmada por el usuario, la valida contra la
// que armó el backend, la envía y, al confirmarse, descuenta los puntos off-chain.
import { and, eq } from 'drizzle-orm';
import type { Address } from '@solana/kit';
import { submitSignedTransaction } from '@/lib/server/chain';
import { db, schema } from '@/lib/server/db';
import { balances } from '@/lib/server/points';
import { errorResponse, HttpError, requireUser } from '@/lib/server/session';

export async function POST(request: Request) {
  try {
    const user = await requireUser(request);
    const { redemptionId, transaction } = (await request.json().catch(() => ({}))) as {
      redemptionId?: string;
      transaction?: string;
    };
    if (!redemptionId || !transaction) throw new HttpError(400, 'bad_request', 'Faltan datos');

    const [r] = await db
      .select()
      .from(schema.redemptions)
      .where(and(eq(schema.redemptions.id, redemptionId), eq(schema.redemptions.userId, user.id)));
    if (!r) throw new HttpError(404, 'not_found', 'Canje inexistente');
    if (r.status !== 'pending' || !r.message) throw new HttpError(409, 'not_pending', 'El canje ya no está pendiente');

    let signature: string;
    try {
      signature = await submitSignedTransaction(transaction, r.message, user.address as Address);
    } catch (e) {
      await db.update(schema.redemptions).set({ status: 'failed' }).where(eq(schema.redemptions.id, r.id));
      throw new HttpError(422, 'tx_failed', e instanceof Error ? e.message : 'No se pudo enviar el canje');
    }

    await db.transaction(async (tx) => {
      await tx
        .update(schema.redemptions)
        .set({ status: 'confirmed', signature, confirmedAt: new Date() })
        .where(eq(schema.redemptions.id, r.id));
      await tx.insert(schema.pointsLedger).values({ userId: user.id, brand: r.brand, delta: -r.amount, reason: 'redeem', ref: r.id });
    });

    const left = (await balances(user.id))[r.brand as 'ct' | 'cs' | 'up'];
    return Response.json({ code: r.code, rewardId: r.rewardId, left });
  } catch (e) {
    return errorResponse(e);
  }
}
