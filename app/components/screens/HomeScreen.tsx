'use client';

import Link from 'next/link';
import { useState } from 'react';
import { ArrowRight, Bell, CalendarBlank, CheckCircle, MapPin, Plus } from '@phosphor-icons/react';
import { Orbit, PinLogo } from '@/components/brand';
import { BRAND_LOOK, BrandTile, rewardOutlook } from '@/components/brandStyle';
import { MISSION_STYLE, MissionTile } from '@/components/missionStyle';
import { BRANDS, MISSIONS, fmtN, type BrandKey, type Mission } from '@/lib/data';
import { levelFor } from '@/lib/levels';
import { useStore } from '@/lib/store';

const FILTERS = [
  ['todas', 'Todas'],
  ['cerca', 'Cerca de ti'],
  ['presencia', 'Presencia'],
  ['redes', 'Redes'],
] as const;
type Filter = (typeof FILTERS)[number][0];

export function HomeScreen() {
  const { balances, progress, done, ready, error, refresh, name, communities, xp, missionsCount } = useStore();
  const [filter, setFilter] = useState<Filter>('todas');
  const lvl = levelFor(xp);

  const missions = Object.values(MISSIONS)
    .filter((m) => communities.includes(m.key))
    .filter((m) => filter === 'todas' || (filter === 'cerca' ? m.near : m.type === filter));

  return (
    <div className="oq-page oq-page--tabs">
      <header className="oq-row">
        <div style={{ display: 'flex', alignItems: 'center', gap: 12 }}>
          <PinLogo size={34} />
          <div>
            <p className="oq-muted" style={{ fontSize: 15, fontWeight: 600 }}>Hola,</p>
            <h1 className="oq-h2" style={{ fontSize: 26 }}>{name?.split(' ')[0] ?? ''}</h1>
          </div>
        </div>
        <button className="btn btn-outline btn-circle" aria-label="Notificaciones">
          <Bell weight="bold" size={22} />
        </button>
      </header>

      {/* Nivel: lo único que suma entre marcas */}
      <Link href="/pasaporte" className="oq-hero" style={{ marginTop: 20, display: 'block' }} aria-label="Tu nivel">
        <Orbit size={190} />
        <p className="oq-eyebrow" style={{ color: 'rgb(255 255 255 / 0.7)' }}>Tu nivel</p>
        <p style={{ marginTop: 8, display: 'flex', alignItems: 'baseline', gap: 10 }}>
          <span className="oq-big" style={{ fontSize: 48 }}>{lvl.level}</span>
          <span style={{ fontSize: 22, fontWeight: 800 }}>{lvl.name}</span>
        </p>
        <div className="oq-bar" style={{ marginTop: 14, maxWidth: 240, background: 'rgb(255 255 255 / 0.15)' }}>
          <div style={{ width: `${Math.round(lvl.progress * 100)}%` }} />
        </div>
        <p style={{ marginTop: 8, color: 'rgb(255 255 255 / 0.8)', fontSize: 14 }}>
          {lvl.to !== null ? `${fmtN(lvl.to - xp)} XP para el nivel ${lvl.level + 1}` : 'Nivel máximo'} ·{' '}
          {missionsCount} {missionsCount === 1 ? 'misión' : 'misiones'}
        </p>
      </Link>

      {error && (
        <div className="card" style={{ marginTop: 14 }}>
          <p style={{ fontWeight: 700 }}>No pudimos cargar tu cuenta</p>
          <p className="oq-muted" style={{ fontSize: 15 }}>{error}</p>
          <button className="btn btn-soft" style={{ alignSelf: 'flex-start' }} onClick={() => void refresh()}>
            Reintentar
          </button>
        </div>
      )}

      {/* Puntos por marca: cada saldo vive y se canjea en su marca */}
      <section style={{ marginTop: 28 }} aria-labelledby="puntos">
        <h2 id="puntos" className="oq-h2">Tus puntos</h2>
        <p className="oq-muted" style={{ fontSize: 14, marginTop: 4 }}>
          Cada marca tiene sus propios puntos y solo se canjean en esa marca.
        </p>
        <div className="oq-stack" style={{ marginTop: 14 }}>
          {communities.map((b) => (
            <BalanceCard key={b} brand={b} balance={ready ? balances[b] : null} />
          ))}
          <Link href="/pasaporte" className="card oq-join-more">
            <Plus weight="bold" size={20} />
            Unirme a más comunidades
          </Link>
        </div>
      </section>

      {/* Misiones */}
      <section style={{ marginTop: 28 }} aria-labelledby="misiones">
        <h2 id="misiones" className="oq-h2">Misiones</h2>
        <div className="oq-chips" style={{ marginTop: 12 }} role="group" aria-label="Filtrar misiones">
          {FILTERS.map(([key, label]) => (
            <button key={key} className="oq-chip" aria-pressed={filter === key} onClick={() => setFilter(key)}>
              {label}
            </button>
          ))}
        </div>
        <div className="oq-stack" style={{ marginTop: 14 }}>
          {missions.map((m) => (
            <MissionCard key={m.id} m={m} progress={progress[m.id] ?? 0} done={!!done[m.id]} />
          ))}
          {missions.length === 0 && (
            <p className="oq-muted" style={{ textAlign: 'center', padding: 24 }}>
              {filter === 'todas'
                ? 'Todavía no hay misiones activas en tus comunidades.'
                : 'No hay misiones con este filtro.'}
            </p>
          )}
        </div>
      </section>
    </div>
  );
}

function BalanceCard({ brand, balance }: { brand: BrandKey; balance: number | null }) {
  const look = BRAND_LOOK[brand];
  const o = rewardOutlook(brand, balance ?? 0);
  const hint =
    balance === null
      ? ' '
      : o.next
        ? `Te faltan ${fmtN(o.next.cost - balance)} para ${o.next.title}`
        : o.total
          ? 'Te alcanza para todos sus premios'
          : 'Todavía no tiene premios';

  return (
    <Link href={`/canjear/${brand}`} className="card oq-balance">
      <div className="oq-row" style={{ alignItems: 'center' }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: 12, minWidth: 0 }}>
          <BrandTile brand={brand} size={44} />
          <span className="card-title" style={{ fontSize: 17 }}>{BRANDS[brand].name}</span>
        </div>
        <span style={{ textAlign: 'right', flex: 'none' }}>
          <span className="oq-big" style={{ fontSize: 30, color: look.ink }}>{balance === null ? '—' : fmtN(balance)}</span>
          <span className="oq-muted" style={{ fontSize: 13, fontWeight: 700, marginLeft: 4 }}>pts</span>
        </span>
      </div>
      <div className="oq-bar" style={{ marginTop: 6 }}>
        <div style={{ width: `${Math.round(o.progress * 100)}%`, background: look.bar }} />
      </div>
      <div className="oq-row" style={{ fontSize: 14 }}>
        <span className="oq-muted" style={{ fontWeight: 600 }}>{hint}</span>
        <span style={{ display: 'inline-flex', alignItems: 'center', gap: 4, fontWeight: 800, color: look.ink, flex: 'none' }}>
          {o.affordable > 0 ? `Canjear (${o.affordable})` : 'Ver premios'}
          <ArrowRight weight="bold" size={16} />
        </span>
      </div>
    </Link>
  );
}

function MissionCard({ m, progress, done }: { m: Mission; progress: number; done: boolean }) {
  const style = MISSION_STYLE[m.type];
  const total = m.steps.length;
  const pct = total ? Math.round((progress / total) * 100) : 0;

  const body = (
    <div style={{ display: 'flex', gap: 14 }}>
      <MissionTile type={m.type} />
      <div style={{ flex: 1, minWidth: 0, display: 'flex', flexDirection: 'column', gap: 6 }}>
        <div className="oq-row" style={{ alignItems: 'flex-start' }}>
          <span className="card-title" style={{ fontSize: 19 }}>{m.title}</span>
          <span className={`tag pill-reward ${done ? '' : style.pill}`} style={{ flex: 'none' }}>
            {done ? <CheckCircle weight="fill" size={16} /> : '+'}
            {done ? 'Hecha' : `${m.reward} pts`}
          </span>
        </div>
        <span className="oq-muted" style={{ fontSize: 15 }}>{m.sub}</span>
        <span className="oq-brand-chip" style={{ background: BRAND_LOOK[m.key].soft, color: BRAND_LOOK[m.key].ink }}>
          Puntos de {BRANDS[m.key].name}
        </span>

        {!done && m.type === 'presencia' && (
          <>
            <div className="oq-bar" style={{ marginTop: 6 }}>
              <div style={{ width: `${pct}%` }} />
            </div>
            <div className="oq-row" style={{ fontSize: 14, fontWeight: 600 }}>
              <span className="oq-muted">{progress} de {total} estaciones</span>
              {m.tags[1] && (
                <span style={{ display: 'inline-flex', alignItems: 'center', gap: 5, color: 'var(--blue-700)' }}>
                  <CalendarBlank weight="bold" size={16} />
                  {m.tags[1]}
                </span>
              )}
            </div>
          </>
        )}
        {!done && m.type !== 'presencia' && (
          <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap', marginTop: 2 }}>
            {m.tags.map((t, i) => (
              <span key={t} className="tag">
                {i === 0 && m.near && <MapPin weight="fill" size={14} />}
                {t}
              </span>
            ))}
          </div>
        )}
      </div>
    </div>
  );

  if (m.soon) return <div className="card" aria-disabled="true">{body}</div>;
  return (
    <Link href={`/misiones/${m.id}`} className="card" style={{ opacity: done ? 0.7 : 1 }}>
      {body}
    </Link>
  );
}
