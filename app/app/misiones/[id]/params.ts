import { notFound } from 'next/navigation';
import { MISSIONS, MISSION_IDS } from '@/lib/data';

/** Misiones con pantalla propia (las "próximamente" no se abren). */
export function missionParams() {
  return MISSION_IDS.filter((id) => !MISSIONS[id].soon).map((id) => ({ id }));
}

export async function resolveMission(params: Promise<{ id: string }>) {
  const { id } = await params;
  const m = MISSIONS[id];
  if (!m || m.soon) notFound();
  return m;
}
