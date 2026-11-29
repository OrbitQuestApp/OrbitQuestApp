// Onboarding del primer ingreso: nombre + comunidades. Al unirse a una comunidad
// se da su bono de bienvenida (demo). Se puede volver a llamar para sumar comunidades.
import { and, eq, inArray, ne, notInArray } from 'drizzle-orm';
import { BRANDS, type BrandKey } from '@/lib/data';
import { db, schema } from '@/lib/server/db';
import { grantWelcomeBonus } from '@/lib/server/points';
import { errorResponse, HttpError, requireUser } from '@/lib/server/session';
import { meState } from '@/lib/server/state';

export async function POST(request: Request) {
  try {
    const user = await requireUser(request);
    const body = (await request.json().catch(() => ({}))) as { name?: unknown; communities?: unknown };

    const name = typeof body.name === 'string' ? body.name.trim().replace(/\s+/g, ' ') : '';
    if (name.length < 2 || name.length > 40) throw new HttpError(400, 'bad_name', 'El nombre debe tener entre 2 y 40 caracteres');
    const communities = Array.isArray(body.communities)
      ? [...new Set(body.communities.filter((c): c is BrandKey => typeof c === 'string' && c in BRANDS))]
      : [];
    if (communities.length === 0) throw new HttpError(400, 'no_communities', 'Elige al menos una comunidad');

    await db.transaction(async (tx) => {
      const [profile] = await tx.select().from(schema.users).where(eq(schema.users.id, user.id)).for('update');
      // Las marcas donde ya hay actividad (misiones o canjes) quedan como comunidad
      // aunque no se elijan: si no, su saldo podría quedar negativo al quitar el bono.
      const active = await tx
        .selectDistinct({ brand: schema.pointsLedger.brand })
        .from(schema.pointsLedger)
        .where(and(eq(schema.pointsLedger.userId, user.id), ne(schema.pointsLedger.reason, 'welcome')));
      for (const a of active) if (a.brand in BRANDS && !communities.includes(a.brand as BrandKey)) communities.push(a.brand as BrandKey);
      // Cuentas creadas antes del onboarding recibieron el bono de todas las marcas:
      // se quita el de las que no eligió (solo si todavía no completó el onboarding).
      if (!profile.onboardedAt) {
        await tx
          .delete(schema.pointsLedger)
          .where(
            and(
              eq(schema.pointsLedger.userId, user.id),
              eq(schema.pointsLedger.reason, 'welcome'),
              notInArray(schema.pointsLedger.brand, communities),
            ),
          );
      }
      await tx
        .update(schema.users)
        .set({ displayName: name, onboardedAt: profile.onboardedAt ?? new Date() })
        .where(eq(schema.users.id, user.id));
      await tx
        .insert(schema.memberships)
        .values(communities.map((brand) => ({ userId: user.id, brand })))
        .onConflictDoNothing();
      const joined = await tx
        .select({ brand: schema.memberships.brand })
        .from(schema.memberships)
        .where(and(eq(schema.memberships.userId, user.id), inArray(schema.memberships.brand, communities)));
      await grantWelcomeBonus(tx, user.id, joined.map((j) => j.brand as BrandKey));
    });

    return Response.json(await meState(user));
  } catch (e) {
    return errorResponse(e);
  }
}
