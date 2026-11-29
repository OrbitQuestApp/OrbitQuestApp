// Estado del usuario que consume la app (perfil, comunidades, saldos, progreso).
import { eq } from 'drizzle-orm';
import type { BrandKey } from '@/lib/data';
import { db, schema } from './db';
import { balances, missionXp } from './points';
import type { SessionUser } from './session';

export type MeState = {
  name: string | null;
  email: string | null;
  /** Wallet del usuario: la app la necesita para pedir la firma del canje; no se muestra. */
  address: string;
  onboarded: boolean;
  communities: BrandKey[];
  balances: Record<BrandKey, number>;
  progress: Record<string, number>;
  done: Record<string, boolean>;
  missionsCount: number;
  xp: number;
};

export async function meState(user: SessionUser): Promise<MeState> {
  const [[profile], members, bal, prog, xp] = await Promise.all([
    db.select().from(schema.users).where(eq(schema.users.id, user.id)),
    db.select().from(schema.memberships).where(eq(schema.memberships.userId, user.id)),
    balances(user.id),
    db.select().from(schema.missionProgress).where(eq(schema.missionProgress.userId, user.id)),
    missionXp(user.id),
  ]);
  const progress: Record<string, number> = {};
  const done: Record<string, boolean> = {};
  for (const p of prog) {
    progress[p.missionId] = p.stepsDone;
    if (p.completedAt) done[p.missionId] = true;
  }
  return {
    name: profile?.displayName ?? null,
    email: profile?.email ?? user.email,
    address: user.address,
    onboarded: !!profile?.onboardedAt,
    communities: members.map((m) => m.brand as BrandKey),
    balances: bal,
    progress,
    done,
    missionsCount: Object.keys(done).length,
    xp,
  };
}
