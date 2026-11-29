'use client';

import Link from 'next/link';
import { useEffect, useLayoutEffect, useState } from 'react';
import { ArrowLeft, CheckCircle, Circle, CircleNotch } from '@phosphor-icons/react';
import { Orbit, Trail } from '@/components/brand';
import { CHECKS, MISSIONS } from '@/lib/data';
import { useStore } from '@/lib/store';

const STEPS = 4;
const R = 92;
const C = 2 * Math.PI * R;

/**
 * Next mantiene montadas las páginas visitadas (Activity). Una verificación es de
 * un solo uso: cuando la pantalla se oculta, la próxima visita arranca de cero.
 */
export function VerifyScreen({ id }: { id: string }) {
  const [instance, setInstance] = useState(0);
  useLayoutEffect(() => () => setInstance((n) => n + 1), []);
  return <VerifyRun key={instance} id={id} />;
}

function VerifyRun({ id }: { id: string }) {
  const m = MISSIONS[id];
  const { done, completeStep, pendingVerify, clearVerify } = useStore();
  const kind = m.type === 'redes' ? 'redes' : 'presencia';
  // Solo se verifica si se llegó desde un toque o desde "Ya publiqué" (verificación pendiente).
  const [job] = useState(() => (pendingVerify?.missionId === id ? pendingVerify : null));
  const stepIndex = job?.stepIndex ?? 0;
  const [alreadyDone] = useState(() => !!done[id]);
  const [v, setV] = useState(() => (alreadyDone ? STEPS : 0));
  const [completes, setCompletes] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (alreadyDone || !job) return;
    clearVerify();
    const timers: ReturnType<typeof setTimeout>[] = [];
    for (let i = 1; i <= STEPS; i++) {
      timers.push(
        setTimeout(() => {
          if (i < STEPS) return setV(i);
          completeStep(id, stepIndex)
            .then((c) => {
              setCompletes(c);
              setV(STEPS);
            })
            .catch((e: Error) => setError(e.message));
        }, i * 600),
      );
    }
    return () => timers.forEach(clearTimeout);
  }, [id, completeStep, stepIndex, alreadyDone, job, clearVerify]);

  if (!job && !alreadyDone) {
    return (
      <div className="oq-page oq-page--full">
        <h1 className="oq-h1" style={{ marginTop: 30 }}>Nada que verificar</h1>
        <p className="oq-muted" style={{ marginTop: 10, fontSize: 17 }}>
          {kind === 'redes'
            ? 'Publica tu foto y toca “Ya publiqué” en la misión.'
            : 'Acerca tu celular a una estación para registrar tu visita.'}
        </p>
        <div className="oq-spacer" />
        <Link href={`/misiones/${id}`} className="btn btn-primary btn-lg">Ver la misión</Link>
      </div>
    );
  }

  const finished = v >= STEPS && !error;
  const stationOnly = finished && !completes && !alreadyDone;
  const status = !finished
    ? `Comprobando ${Math.min(v + 1, STEPS)} de ${STEPS}`
    : stationOnly
      ? `Estación ${stepIndex + 1} registrada`
      : '¡Misión cumplida!';

  return (
    <div className="oq-page oq-page--full">
      <div className="oq-row">
        <Link href={`/misiones/${id}`} className="btn btn-outline btn-circle" aria-label="Volver">
          <ArrowLeft weight="bold" size={22} />
        </Link>
        <span className="oq-muted" style={{ fontSize: 17, fontWeight: 700 }}>
          {kind === 'redes' ? 'Verificando publicación' : 'Verificando presencia'}
        </span>
        <span style={{ width: 48 }} />
      </div>

      <div className="oq-visual" style={{ marginTop: 24 }}>
        <svg width="220" height="220" viewBox="0 0 220 220" role="img" aria-label={status}>
          <circle cx="110" cy="110" r={R} fill="none" stroke="var(--line)" strokeWidth="16" />
          <circle
            cx="110" cy="110" r={R} fill="none" stroke="var(--blue)" strokeWidth="16" strokeLinecap="round"
            strokeDasharray={C} strokeDashoffset={C * (1 - v / STEPS)} transform="rotate(-90 110 110)"
            style={{ transition: 'stroke-dashoffset .5s ease' }}
          />
          <text x="110" y="104" textAnchor="middle" fontSize="15" fontWeight="700" letterSpacing="2" fill="var(--muted)">
            CHEQUEOS
          </text>
          <text x="110" y="150" textAnchor="middle" fontSize="56" fontWeight="800" fill="var(--ink)">
            {v}/{STEPS}
          </text>
        </svg>
      </div>

      <div style={{ display: 'flex', justifyContent: 'center', marginTop: 16 }}>
        <span className={`tag ${finished ? 'tag-blue' : ''}`} style={{ fontSize: 15, padding: '8px 16px' }}>
          {finished && <CheckCircle weight="fill" size={18} />}
          {status}
        </span>
      </div>

      <div className="card oq-divided" style={{ marginTop: 20, gap: 0, padding: '4px 18px' }}>
        {CHECKS[kind].map((label, i) => {
          const ok = i < v;
          const cur = i === v;
          return (
            <div key={label} className="oq-row" style={{ minHeight: 58, opacity: ok || cur ? 1 : 0.45 }}>
              <span style={{ fontSize: 16, fontWeight: 600 }}>{label}</span>
              {ok ? (
                <CheckCircle weight="fill" size={28} className="oq-check-icon" />
              ) : cur ? (
                <CircleNotch weight="bold" size={26} color="var(--subtle)" className="oq-spin" />
              ) : (
                <Circle weight="bold" size={26} color="var(--line)" />
              )}
            </div>
          );
        })}
      </div>

      {finished && !stationOnly && (
        <section className="oq-hero" style={{ marginTop: 14, padding: '20px 22px' }}>
          <Orbit size={170} style={{ right: -70, top: -70 }} />
          <p style={{ color: 'rgb(255 255 255 / 0.75)', fontSize: 15, fontWeight: 600 }}>Sumado a tu saldo</p>
          <p className="oq-big" style={{ fontSize: 40, marginTop: 6 }}>+{m.reward} puntos</p>
          <p style={{ color: 'rgb(255 255 255 / 0.75)', fontSize: 15, marginTop: 4 }}>{m.brand}</p>
        </section>
      )}
      {error && (
        <div className="card" style={{ marginTop: 14, borderColor: 'var(--violet-300)' }}>
          <p style={{ fontWeight: 700 }}>No pudimos registrar este paso</p>
          <p className="oq-muted" style={{ fontSize: 15 }}>{error}</p>
        </div>
      )}
      {stationOnly && (
        <div className="card" style={{ marginTop: 14, alignItems: 'center', textAlign: 'center' }}>
          <Trail width={200} />
          <p style={{ fontSize: 16, fontWeight: 600 }}>
            Te faltan {m.steps.length - stepIndex - 1} estaciones para completar la misión.
          </p>
        </div>
      )}

      <div className="oq-spacer" />
      {(finished || error) && (
        <Link href="/" className="btn btn-outline btn-lg" style={{ marginTop: 24 }}>
          Volver a misiones
        </Link>
      )}
    </div>
  );
}
