// Registra un paso de una misión (una estación de presencia, o la publicación de
// una misión de redes). Al completar la misión suma los puntos al ledger off-chain.
// Prototipo: la verificación real (CMAC del tag NFC, búsqueda de la publicación)
// todavía no existe; el paso se acepta tal cual.
import { and, eq } from 'drizzle-orm';
import { MISSIONS } from '@/lib/data';
import { db, schema } from '@/lib/server/db';
import { errorResponse, HttpError, requireUser } from '@/lib/server/session';
import { meState } from '@/lib/server/state';
import { isMember } from '@/lib/server/points';

export async function POST(request: Request, ctx: RouteContext<'/api/missions/[id]/step'>) {
  try {
    const user = await requireUser(request);
    const { id } = await ctx.params;
    const m = MISSIONS[id];
    if (!m || m.soon) throw new HttpError(404, 'not_found', 'Misión inexistente');
    if (!(await isMember(user.id, m.key))) throw new HttpError(403, 'not_member', `Únete a ${m.brand} para hacer esta misión`);
    const body = (await request.json().catch(() => ({}))) as { stepIndex?: number };

    const total = Math.max(m.steps.length, 1);
    let completes = false;
    await db.transaction(async (tx) => {
      const [cur] = await tx
        .select()
        .from(schema.missionProgress)
        .where(and(eq(schema.missionProgress.userId, user.id), eq(schema.missionProgress.missionId, id)))
        .for('update');
      if (cur?.completedAt) return; // ya completada: idempotente
      const done = cur?.stepsDone ?? 0;
      // Idempotente: si el cliente reintenta el mismo paso, no avanza dos veces.
      if (m.type === 'presencia' && typeof body.stepIndex === 'number' && body.stepIndex < done) return;
      const next = m.type === 'presencia' ? done + 1 : total;
      completes = next >= total;
      await tx
        .insert(schema.missionProgress)
        .values({ userId: user.id, missionId: id, stepsDone: next, completedAt: completes ? new Date() : null })
        .onConflictDoUpdate({
          target: [schema.missionProgress.userId, schema.missionProgress.missionId],
          set: { stepsDone: next, completedAt: completes ? new Date() : null, updatedAt: new Date() },
        });
      if (completes) {
        await tx.insert(schema.pointsLedger).values({ userId: user.id, brand: m.key, delta: m.reward, reason: 'mission', ref: id });
      }
    });

    return Response.json({ completes, state: await meState(user) });
  } catch (e) {
    return errorResponse(e);
  }
}
