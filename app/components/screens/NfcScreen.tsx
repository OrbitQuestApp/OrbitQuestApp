'use client';

import { useRouter } from 'next/navigation';
import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { X } from '@phosphor-icons/react';
import { Rings } from '@/components/Rings';
import { MISSIONS } from '@/lib/data';
import { useStore } from '@/lib/store';

/**
 * "Acerca tu celular". Con `missionId` viene desde el detalle de una misión;
 * sin él (pestaña Acercar) usa la primera misión de presencia pendiente.
 */
export function NfcScreen({ missionId }: { missionId?: string }) {
  const router = useRouter();
  const { progress, done, communities, beginVerify } = useStore();
  const [reading, setReading] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  useEffect(() => () => { if (timer.current) clearTimeout(timer.current); }, []);
  // Al ocultarse (Activity) vuelve al estado inicial para el próximo toque.
  useLayoutEffect(() => () => setReading(false), []);

  const id =
    missionId ??
    Object.values(MISSIONS).find(
      (m) => m.type === 'presencia' && !m.soon && !done[m.id] && communities.includes(m.key),
    )?.id;
  const m = id ? MISSIONS[id] : undefined;
  const active = !!m && !done[m.id];
  const station = m ? Math.min((progress[m.id] ?? 0) + 1, m.steps.length) : 0;

  const title = !active
    ? 'No hay estaciones activas cerca'
    : reading
      ? 'Te encontramos'
      : 'Acerca tu celular al punto OrbitQuest';
  const body = !active
    ? 'Cuando estés junto a un punto de una marca aliada, acércate y listo.'
    : reading
      ? 'Confirmando tu visita…'
      : `Es el disco en el mostrador de ${m!.stationPlace ?? 'la estación'}. No necesitas abrir nada más.`;

  const touch = () => {
    if (reading || !m) return;
    setReading(true);
    const missionId = m.id;
    timer.current = setTimeout(() => {
      beginVerify(missionId);
      router.push(`/misiones/${missionId}/verificando`);
    }, 1300);
  };

  return (
    <div className="oq-page oq-page--full">
      <div className="oq-row" style={{ justifyContent: 'flex-start', gap: 14 }}>
        <button className="btn btn-outline btn-circle" onClick={() => router.back()} aria-label="Volver">
          <X weight="bold" size={22} />
        </button>
        <span className="oq-muted" style={{ fontSize: 16, fontWeight: 600 }}>
          {active ? `${m!.title} · Estación ${station}` : 'Acercar'}
        </span>
      </div>

      <div className="oq-visual" style={{ height: 300, marginTop: 36 }}>
        <Rings size={250} reading={reading} />
      </div>
      <h1 className="oq-h1" style={{ marginTop: 28, fontSize: 30, textWrap: 'pretty' }}>{title}</h1>
      <p className="oq-muted" style={{ marginTop: 10, fontSize: 17, textWrap: 'pretty' }}>{body}</p>

      <div className="oq-spacer" />
      {active && !reading && (
        <button className="btn btn-primary btn-lg" style={{ marginTop: 24 }} onClick={touch}>
          Simular toque
        </button>
      )}
      <p className="oq-muted" style={{ marginTop: 12, fontSize: 13, textAlign: 'center' }}>
        Prototipo: el botón simula el toque físico
      </p>
    </div>
  );
}
