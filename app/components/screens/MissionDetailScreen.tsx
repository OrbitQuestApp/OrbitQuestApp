'use client';

import Link from 'next/link';
import { useState } from 'react';
import {
  ArrowLeft, Check, CheckCircle, Circle, ContactlessPayment, Copy, PaperPlaneTilt, SealCheck, Storefront,
} from '@phosphor-icons/react';
import { Orbit } from '@/components/brand';
import { MISSION_STYLE } from '@/components/missionStyle';
import { MISSIONS, fmtN } from '@/lib/data';
import { useStore } from '@/lib/store';

export function MissionDetailScreen({ id }: { id: string }) {
  const m = MISSIONS[id];
  const { Icon, label } = MISSION_STYLE[m.type];
  const { progress, done, beginVerify } = useStore();
  const [copied, setCopied] = useState(false);
  const p = progress[id] ?? 0;
  const isDone = !!done[id];
  const budgetPct = m.budget ? Math.round(((m.delivered ?? 0) / m.budget) * 100) : 0;

  let cta: { label: string; href?: string; Icon: typeof Check };
  if (isDone) cta = { label: 'Misión completada', Icon: Check };
  else if (m.type === 'presencia') cta = { label: `Acercar en estación ${p + 1}`, href: `/misiones/${id}/acercar`, Icon: ContactlessPayment };
  else cta = { label: 'Ya publiqué con #NocheSur', href: `/misiones/${id}/verificando`, Icon: PaperPlaneTilt };

  return (
    <>
      <div className="oq-page oq-page--cta">
        <div className="oq-row">
          <Link href="/" className="btn btn-outline btn-circle" aria-label="Volver">
            <ArrowLeft weight="bold" size={22} />
          </Link>
          <span className="tag tag-outline">
            <SealCheck weight="fill" size={18} color="var(--blue)" />
            Marca verificada
          </span>
        </div>

        <section className="oq-hero" style={{ marginTop: 20, minHeight: 230, display: 'flex', flexDirection: 'column' }}>
          <Orbit size={240} style={{ right: -60, top: 'auto', bottom: -100 }} />
          <span className="oq-tile oq-tile--white oq-tile--lg" style={{ background: 'var(--white)', color: m.type === 'redes' ? 'var(--violet)' : 'var(--blue)' }}>
            <Icon weight="bold" size={32} />
          </span>
          <div className="oq-spacer" />
          <p className="oq-eyebrow" style={{ color: 'rgb(255 255 255 / 0.7)', marginTop: 24 }}>
            {label} · {m.brand}
          </p>
          <h1 className="oq-h1" style={{ marginTop: 6, maxWidth: '75%' }}>{m.title}</h1>
        </section>

        <p className="oq-muted" style={{ fontSize: 16, marginTop: 16 }}>{m.sub}</p>

        <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 12, marginTop: 16 }}>
          <div className="card">
            <span className="oq-muted" style={{ fontWeight: 600 }}>Premio</span>
            <span className="oq-big" style={{ fontSize: 34, color: 'var(--blue)' }}>+{m.reward}</span>
            <span className="oq-muted" style={{ fontSize: 14 }}>puntos {m.brand}</span>
          </div>
          <div className="card">
            <span className="oq-muted" style={{ fontWeight: 600 }}>Alcanza para</span>
            <span className="oq-big" style={{ fontSize: 30 }}>{m.canje}</span>
            <span className="oq-muted" style={{ fontSize: 14 }}>{m.canjeSub}</span>
          </div>
        </div>

        <div className="card" style={{ marginTop: 12, gap: 4 }}>
          <h2 className="card-title" style={{ fontSize: 19, marginBottom: 4 }}>Pasos</h2>
          {m.steps.map((s, i) => {
            const ok = i < p || isDone;
            return (
              <div key={s} className={`oq-step${ok ? ' is-done' : ''}`}>
                {ok ? (
                  <CheckCircle weight="fill" size={30} className="oq-check-icon" />
                ) : (
                  <Circle weight="bold" size={30} color="var(--line)" />
                )}
                <span>{s}</span>
              </div>
            );
          })}
        </div>

        {m.type === 'redes' && m.caption && (
          <div className="card" style={{ marginTop: 12 }}>
            <span className="oq-eyebrow" style={{ color: 'var(--violet)' }}>Texto sugerido</span>
            <p style={{ fontSize: 17, fontWeight: 600 }}>{m.caption}</p>
            <button
              className="btn btn-soft"
              style={{ alignSelf: 'flex-start', marginTop: 4 }}
              onClick={() => {
                navigator.clipboard?.writeText(m.caption!).catch(() => {});
                setCopied(true);
              }}
            >
              <Copy weight="bold" size={18} />
              {copied ? 'Copiado' : 'Copiar texto'}
            </button>
          </div>
        )}

        {m.budget && (
          <div className="card" style={{ marginTop: 12, background: 'var(--blue-50)', borderColor: 'var(--blue-50)' }}>
            <div className="oq-row">
              <span style={{ display: 'inline-flex', alignItems: 'center', gap: 8, fontWeight: 700, fontSize: 16 }}>
                <Storefront weight="fill" size={22} color="var(--blue)" />
                Disponibilidad
              </span>
              <span style={{ fontWeight: 800 }}>
                {fmtN(m.delivered ?? 0)} / {fmtN(m.budget)}
              </span>
            </div>
            <div className="oq-bar oq-bar--soft" style={{ marginTop: 6 }}>
              <div style={{ width: `${budgetPct}%` }} />
            </div>
            <p style={{ fontSize: 14, color: 'var(--blue-700)', marginTop: 2 }}>
              Puntos ya entregados por {m.brand} en esta misión
            </p>
          </div>
        )}
      </div>

      <div className="oq-cta">
        {cta.href ? (
          <Link
            href={cta.href}
            className="btn btn-primary btn-lg"
            onClick={() => m.type === 'redes' && beginVerify(id)}
          >
            <cta.Icon weight="bold" size={22} />
            {cta.label}
          </Link>
        ) : (
          <button className="btn btn-primary btn-lg" disabled>
            <cta.Icon weight="bold" size={22} />
            {cta.label}
          </button>
        )}
      </div>
    </>
  );
}
