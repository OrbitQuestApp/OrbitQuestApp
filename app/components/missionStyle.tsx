'use client';

import { Camera, ChartBar, ContactlessPayment, type Icon } from '@phosphor-icons/react';
import type { MissionType } from '@/lib/data';

/** Icono y color de cada tipo de misión: presencia azul, redes violeta, encuesta tinta. */
export const MISSION_STYLE: Record<MissionType, { Icon: Icon; tile: string; pill: string; label: string }> = {
  presencia: { Icon: ContactlessPayment, tile: 'oq-tile--blue', pill: 'tag-blue', label: 'Presencia' },
  redes: { Icon: Camera, tile: 'oq-tile--violet', pill: 'tag-violet', label: 'Redes' },
  encuesta: { Icon: ChartBar, tile: 'oq-tile--ink', pill: 'tag-blue', label: 'Encuesta' },
};

export function MissionTile({ type, large = false }: { type: MissionType; large?: boolean }) {
  const { Icon, tile } = MISSION_STYLE[type];
  return (
    <span className={`oq-tile ${tile}${large ? ' oq-tile--lg' : ''}`}>
      <Icon weight="bold" size={large ? 32 : 26} />
    </span>
  );
}
