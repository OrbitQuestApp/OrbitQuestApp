'use client';

import Link from 'next/link';
import { Clock, Coins } from '@phosphor-icons/react';
import { Rings } from '@/components/Rings';
import { BRANDS, REWARDS, fmtN } from '@/lib/data';
import { useStore } from '@/lib/store';

export function VoucherScreen() {
  const { voucher } = useStore();
  const r = voucher ? REWARDS.find((x) => x.id === voucher.rewardId) : undefined;

  if (!voucher || !r) {
    return (
      <div className="oq-page oq-page--full">
        <h1 className="oq-h1" style={{ marginTop: 30 }}>No hay un canje activo</h1>
        <p className="oq-muted" style={{ marginTop: 10, fontSize: 17 }}>Elige un premio en la sección Canjear.</p>
        <div className="oq-spacer" />
        <Link href="/canjear" className="btn btn-primary btn-lg">Ir a Canjear</Link>
      </div>
    );
  }

  return (
    <div className="oq-page oq-page--full">
      <p className="oq-eyebrow" style={{ color: 'var(--violet)', marginTop: 16 }}>
        Canje listo · {BRANDS[r.key].name}
      </p>
      <h1 className="oq-h1" style={{ marginTop: 8 }}>{r.title}</h1>

      <div className="oq-visual" style={{ height: 220, marginTop: 16 }}>
        <Rings size={200} />
      </div>

      <div className="card" style={{ alignItems: 'center', textAlign: 'center', gap: 10, padding: 22 }}>
        <p className="oq-muted" style={{ fontSize: 16, textWrap: 'pretty' }}>
          Muestra este código en caja:
        </p>
        <p className="oq-big" style={{ fontSize: 44, letterSpacing: '0.1em', color: 'var(--violet)' }}>{voucher.code}</p>
        <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap', justifyContent: 'center' }}>
          <span className="tag tag-violet"><Clock weight="bold" size={15} />Válido hasta el {new Date(voucher.expiresAt).toLocaleDateString('es-BO', { day: 'numeric', month: 'long' })}</span>
          <span className="tag"><Coins weight="bold" size={15} />Te quedan {fmtN(voucher.left)} pts en {BRANDS[r.key].name}</span>
        </div>
      </div>

      <div className="oq-spacer" />
      <Link href={`/canjear/${r.key}`} className="btn btn-outline btn-lg" style={{ marginTop: 24 }}>Listo</Link>
    </div>
  );
}
