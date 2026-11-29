// Saldos off-chain (F4). Ganar suma al ledger; un canje confirmado resta.
// `earned` (todo lo ganado) es el total acumulado que se sincroniza on-chain
// con sync_points: siempre crece, así que respeta la monotonía (regla 7).
import { and, eq, gt, sql } from 'drizzle-orm';
import { db, schema } from './db';
import type { BrandKey } from '@/lib/data';

type Tx = Parameters<Parameters<typeof db.transaction>[0]>[0];

/** Bono de bienvenida de la demo (devnet), para poder probar canjes desde el primer ingreso. */
export const WELCOME_BONUS: Record<BrandKey, number> = { ct: 500, cs: 400, up: 250 };

/** Da el bono de bienvenida de cada marca a la que se une el usuario (una sola vez por marca). */
export async function grantWelcomeBonus(tx: Tx, userId: string, brands: BrandKey[]) {
  if (brands.length === 0) return;
  const already = await tx
    .select({ brand: schema.pointsLedger.brand })
    .from(schema.pointsLedger)
    .where(and(eq(schema.pointsLedger.userId, userId), eq(schema.pointsLedger.reason, 'welcome')));
  const have = new Set(already.map((r) => r.brand));
  const rows = brands
    .filter((b) => !have.has(b))
    .map((brand) => ({ userId, brand, delta: WELCOME_BONUS[brand], reason: 'welcome', ref: null }));
  if (rows.length) await tx.insert(schema.pointsLedger).values(rows);
}

/** XP = puntos ganados completando misiones (no cuenta bonos ni canjes). */
export async function missionXp(userId: string): Promise<number> {
  const [r] = await db
    .select({ total: sql<string>`coalesce(sum(${schema.pointsLedger.delta}), 0)` })
    .from(schema.pointsLedger)
    .where(and(eq(schema.pointsLedger.userId, userId), eq(schema.pointsLedger.reason, 'mission')));
  return Number(r.total);
}

export async function balances(userId: string): Promise<Record<BrandKey, number>> {
  const rows = await db
    .select({ brand: schema.pointsLedger.brand, total: sql<string>`coalesce(sum(${schema.pointsLedger.delta}), 0)` })
    .from(schema.pointsLedger)
    .where(eq(schema.pointsLedger.userId, userId))
    .groupBy(schema.pointsLedger.brand);
  const out: Record<BrandKey, number> = { ct: 0, cs: 0, up: 0 };
  for (const r of rows) if (r.brand in out) out[r.brand as BrandKey] = Number(r.total);
  return out;
}

/** Total ganado (acumulado) en una marca: el `new_total` de sync_points. */
export async function earned(userId: string, brand: BrandKey): Promise<number> {
  const [r] = await db
    .select({ total: sql<string>`coalesce(sum(${schema.pointsLedger.delta}), 0)` })
    .from(schema.pointsLedger)
    .where(and(eq(schema.pointsLedger.userId, userId), eq(schema.pointsLedger.brand, brand), gt(schema.pointsLedger.delta, 0)));
  return Number(r.total);
}


/** ¿El usuario se unió a esta comunidad? */
export async function isMember(userId: string, brand: BrandKey): Promise<boolean> {
  const [r] = await db
    .select({ brand: schema.memberships.brand })
    .from(schema.memberships)
    .where(and(eq(schema.memberships.userId, userId), eq(schema.memberships.brand, brand)))
    .limit(1);
  return !!r;
}
