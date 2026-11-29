'use client';

import Link from 'next/link';
import { useState } from 'react';
import {
  Camera, CircleNotch, ContactlessPayment, EnvelopeSimple, LockSimple, Megaphone, Plus, SignOut, type Icon,
} from '@phosphor-icons/react';
import { usePrivy } from '@privy-io/react-auth';
import { BRANDS, BRAND_KEYS, MISSIONS, fmtN, type BrandKey, type MissionType } from '@/lib/data';
import { levelFor } from '@/lib/levels';
import { useStore } from '@/lib/store';

const AVATAR: Record<BrandKey, { bg: string; fg: string; btn: string }> = {
  ct: { bg: 'var(--blue-50)', fg: 'var(--blue-700)', btn: 'btn-blue' },
  cs: { bg: 'var(--violet-50)', fg: 'var(--violet-700)', btn: 'btn-soft' },
  up: { bg: 'var(--bg)', fg: 'var(--ink-2)', btn: 'btn-outline' },
};

const R = 46;
const C = 2 * Math.PI * R;

export function PassportScreen() {
  const { name, email, balances, missionsCount, done, communities, xp, onboard } = useStore();
  const { logout } = usePrivy();
  const [joining, setJoining] = useState<BrandKey | null>(null);
  const lvl = levelFor(xp);

  // Insignias según lo que hizo el usuario.
  const doneTypes = new Set<MissionType>(Object.keys(done).filter((id) => done[id]).map((id) => MISSIONS[id]?.type));
  const badges: { label: string; Icon: Icon; tile: string; earned: boolean }[] = [
    { label: 'Presencia', Icon: ContactlessPayment, tile: 'oq-tile--blue', earned: doneTypes.has('presencia') },
    { label: 'Fotógrafo', Icon: Camera, tile: 'oq-tile--violet', earned: doneTypes.has('redes') },
    { label: 'Embajador', Icon: Megaphone, tile: 'oq-tile--ink', earned: communities.length === BRAND_KEYS.length },
  ];
  const others = BRAND_KEYS.filter((b) => !communities.includes(b));

  const join = async (b: BrandKey) => {
    if (!name || joining) return;
    setJoining(b);
    try {
      await onboard(name, [...communities, b]);
    } finally {
      setJoining(null);
    }
  };

  return (
    <div className="oq-page oq-page--tabs">
      <h1 className="oq-h1" style={{ marginTop: 8 }}>Pasaporte</h1>

      <section className="oq-hero" style={{ marginTop: 18, display: 'flex', alignItems: 'center', gap: 18 }}>
        <svg width="112" height="112" viewBox="0 0 112 112" role="img" aria-label={`Nivel ${lvl.level}`} style={{ flex: 'none' }}>
          <circle cx="56" cy="56" r={R} fill="none" stroke="rgb(255 255 255 / 0.12)" strokeWidth="10" />
          <circle
            cx="56" cy="56" r={R} fill="none" stroke="var(--blue)" strokeWidth="10" strokeLinecap="round"
            strokeDasharray={C} strokeDashoffset={C * (1 - lvl.progress)} transform="rotate(-90 56 56)"
          />
          <text x="56" y="48" textAnchor="middle" fontSize="11" fontWeight="700" letterSpacing="1.5" fill="rgb(255 255 255 / 0.75)">NIVEL</text>
          <text x="56" y="78" textAnchor="middle" fontSize="34" fontWeight="800" fill="#fff">{lvl.level}</text>
        </svg>
        <div style={{ minWidth: 0 }}>
          <p style={{ fontSize: 22, fontWeight: 800, letterSpacing: '-0.02em', overflowWrap: 'anywhere' }}>{name}</p>
          <p style={{ color: 'rgb(255 255 255 / 0.75)', marginTop: 2 }}>
            {lvl.name} · {fmtN(xp)}
            {lvl.to !== null ? ` / ${fmtN(lvl.to)}` : ''} XP
          </p>
          <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap', marginTop: 12 }}>
            <span className="tag tag-dark">
              {missionsCount} {missionsCount === 1 ? 'misión' : 'misiones'}
            </span>
            <span className="tag tag-dark">
              {communities.length} {communities.length === 1 ? 'comunidad' : 'comunidades'}
            </span>
          </div>
        </div>
      </section>

      <h2 className="oq-h2" style={{ marginTop: 28, marginBottom: 12 }}>Insignias</h2>
      <div className="oq-badges" style={{ gridTemplateColumns: 'repeat(3, minmax(0, 1fr))' }}>
        {badges.map(({ label, Icon, tile, earned }) => (
          <div key={label} className={`oq-badge${earned ? '' : ' is-locked'}`}>
            <span className={`oq-tile ${earned ? tile : ''}`} style={earned ? undefined : { background: 'var(--line)', color: 'var(--subtle)' }}>
              {earned ? <Icon weight="bold" size={24} /> : <LockSimple weight="bold" size={22} />}
            </span>
            {label}
          </div>
        ))}
      </div>
      {doneTypes.size === 0 && (
        <p className="oq-muted" style={{ fontSize: 14, marginTop: 10 }}>Completa tu primera misión para ganar una insignia.</p>
      )}

      <h2 className="oq-h2" style={{ marginTop: 28, marginBottom: 12 }}>Tus comunidades</h2>
      <div className="oq-stack" style={{ gap: 10 }}>
        {communities.map((k) => (
          <div key={k} className="card" style={{ flexDirection: 'row', alignItems: 'center', gap: 14, padding: '14px 16px' }}>
            <span className="oq-avatar" style={{ background: AVATAR[k].bg, color: AVATAR[k].fg }}>{BRANDS[k].initials}</span>
            <div style={{ flex: 1, minWidth: 0 }}>
              <div className="card-title">{BRANDS[k].name}</div>
              <div className="oq-muted" style={{ fontSize: 14 }}>{fmtN(balances[k])} puntos</div>
            </div>
            <Link href={`/canjear/${k}`} className={`btn ${AVATAR[k].btn}`}>Canjear</Link>
          </div>
        ))}
        {others.map((k) => (
          <div key={k} className="card" style={{ flexDirection: 'row', alignItems: 'center', gap: 14, padding: '14px 16px', borderStyle: 'dashed' }}>
            <span className="oq-avatar" style={{ background: 'var(--bg)', color: 'var(--subtle)' }}>{BRANDS[k].initials}</span>
            <div style={{ flex: 1, minWidth: 0 }}>
              <div className="card-title">{BRANDS[k].name}</div>
              <div className="oq-muted" style={{ fontSize: 14 }}>{BRANDS[k].about}</div>
            </div>
            <button className="btn btn-soft" onClick={() => void join(k)} disabled={!!joining}>
              {joining === k ? <CircleNotch weight="bold" size={18} className="oq-spin" /> : <Plus weight="bold" size={18} />}
              Unirme
            </button>
          </div>
        ))}
      </div>

      <h2 className="oq-h2" style={{ marginTop: 28, marginBottom: 12 }}>Tu cuenta</h2>
      <div className="card" style={{ flexDirection: 'row', gap: 14, alignItems: 'center' }}>
        <span className="oq-tile oq-tile--violet"><EnvelopeSimple weight="bold" size={24} /></span>
        <div style={{ minWidth: 0 }}>
          <div className="card-title" style={{ overflowWrap: 'anywhere' }}>{email ?? 'Cuenta OrbitQuest'}</div>
          <p className="oq-muted" style={{ fontSize: 14 }}>Participar no tiene ningún costo para ti.</p>
        </div>
      </div>
      <button className="btn btn-ghost btn-lg" style={{ marginTop: 10 }} onClick={() => void logout()}>
        <SignOut weight="bold" size={20} />
        Cerrar sesión
      </button>
    </div>
  );
}
