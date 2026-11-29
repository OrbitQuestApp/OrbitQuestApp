'use client';

import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useLayoutEffect, useState } from 'react';
import { CheckCircle, CircleNotch, Gift, Info } from '@phosphor-icons/react';
import { BRAND_LOOK, BrandTile, rewardOutlook, rewardsOf } from '@/components/brandStyle';
import { BRANDS, fmtN, type BrandKey } from '@/lib/data';
import { useStore } from '@/lib/store';

/**
 * Canjear en una marca. Los puntos de cada marca solo se canjean en esa marca,
 * así que la pantalla siempre trabaja sobre una sola (sin sumar saldos).
 */
export function RedeemScreen({ brand: wanted }: { brand?: BrandKey }) {
  const router = useRouter();
  const { balances, redeem, communities, ready } = useStore();
  const brand: BrandKey | undefined = wanted && communities.includes(wanted) ? wanted : communities[0];
  const [sheet, setSheet] = useState<string | null>(null);
  const [confirming, setConfirming] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // Next mantiene montadas las páginas visitadas (Activity): la hoja de
  // confirmación es transitoria, así que se cierra cuando la pantalla se oculta.
  useLayoutEffect(
    () => () => {
      setSheet(null);
      setConfirming(false);
      setError(null);
    },
    [],
  );

  if (!brand) {
    return (
      <div className="oq-page oq-page--tabs">
        <h1 className="oq-h1" style={{ marginTop: 8 }}>Canjear</h1>
        <p className="oq-muted" style={{ marginTop: 10, fontSize: 16 }}>Únete a una comunidad desde tu pasaporte para ver sus premios.</p>
        <Link href="/pasaporte" className="btn btn-primary" style={{ alignSelf: 'flex-start', marginTop: 16 }}>Ir al pasaporte</Link>
      </div>
    );
  }

  const look = BRAND_LOOK[brand];
  const balance = balances[brand];
  const outlook = rewardOutlook(brand, balance);
  // Primero lo que ya alcanza, después lo más cercano.
  const rewards = rewardsOf(brand).sort((a, b) => Number(b.cost <= balance) - Number(a.cost <= balance) || a.cost - b.cost);
  const sel = rewards.find((r) => r.id === sheet);

  const confirm = async () => {
    if (!sel || confirming) return;
    setConfirming(true);
    setError(null);
    try {
      await redeem(sel.id);
      setSheet(null);
      setConfirming(false);
      router.push('/voucher');
    } catch (e) {
      setError((e as Error).message);
      setConfirming(false);
    }
  };

  return (
    <>
      <div className="oq-page oq-page--tabs">
        <h1 className="oq-h1" style={{ marginTop: 8 }}>Canjear</h1>

        {communities.length > 1 && (
          <div className="oq-chips" style={{ marginTop: 16 }} role="group" aria-label="Elige la marca">
            {communities.map((b) => (
              <Link
                key={b}
                href={`/canjear/${b}`}
                className="oq-chip oq-chip--brand"
                aria-pressed={b === brand}
                aria-current={b === brand ? 'page' : undefined}
                replace
              >
                <BrandTile brand={b} size={26} />
                {BRANDS[b].name}
              </Link>
            ))}
          </div>
        )}

        {/* Saldo de esta marca */}
        <section className="card" style={{ marginTop: 16, background: look.soft, borderColor: look.soft, gap: 6 }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: 12 }}>
            <BrandTile brand={brand} size={44} />
            <div>
              <p className="oq-muted" style={{ fontSize: 14, fontWeight: 700 }}>Tienes en {BRANDS[brand].name}</p>
              <p>
                <span className="oq-big" style={{ fontSize: 40, color: look.ink }}>{ready ? fmtN(balance) : '—'}</span>
                <span style={{ fontWeight: 800, marginLeft: 6, color: look.ink }}>puntos</span>
              </p>
            </div>
          </div>
          <p style={{ fontSize: 14, color: look.ink, fontWeight: 600 }}>
            {outlook.affordable > 0
              ? `Te alcanza para ${outlook.affordable} ${outlook.affordable === 1 ? 'premio' : 'premios'}.`
              : outlook.next
                ? `Te faltan ${fmtN(outlook.next.cost - balance)} puntos para tu primer premio.`
                : 'Esta marca todavía no tiene premios.'}
          </p>
          <p className="oq-muted" style={{ fontSize: 13, display: 'flex', gap: 6, alignItems: 'center' }}>
            <Info weight="bold" size={15} />
            Estos puntos solo se canjean en {BRANDS[brand].name}.
          </p>
        </section>

        <h2 className="oq-h2" style={{ marginTop: 24 }}>Premios</h2>
        <div className="oq-stack" style={{ marginTop: 12 }}>
          {rewards.map((r) => {
            const ok = balance >= r.cost;
            const pct = Math.min(balance / r.cost, 1);
            return (
              <div key={r.id} className="card">
                <div className="oq-row" style={{ alignItems: 'flex-start' }}>
                  <div style={{ minWidth: 0 }}>
                    <div className="card-title">{r.title}</div>
                    <div className="oq-muted" style={{ fontSize: 15 }}>{r.sub}</div>
                  </div>
                  <span className="tag" style={{ flex: 'none', fontWeight: 800, background: look.soft, color: look.ink }}>
                    {fmtN(r.cost)} pts
                  </span>
                </div>
                {!ok && (
                  <div className="oq-bar" style={{ marginTop: 4 }}>
                    <div style={{ width: `${Math.round(pct * 100)}%`, background: look.bar }} />
                  </div>
                )}
                <div className="oq-row" style={{ marginTop: 4 }}>
                  <span
                    style={{
                      fontSize: 14, fontWeight: 700, display: 'inline-flex', gap: 6, alignItems: 'center',
                      color: ok ? 'var(--blue-700)' : 'var(--muted)',
                    }}
                  >
                    {ok ? (
                      <>
                        <CheckCircle weight="fill" size={17} />
                        Disponible
                      </>
                    ) : (
                      `Te faltan ${fmtN(r.cost - balance)} pts`
                    )}
                  </span>
                  <button
                    className={`btn ${ok ? 'btn-primary' : 'btn-outline'}`}
                    disabled={!ok}
                    onClick={() => {
                      setError(null);
                      setSheet(r.id);
                    }}
                  >
                    Canjear
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      </div>

      {sel && (
        <div className="oq-sheet-backdrop" onClick={() => !confirming && setSheet(null)}>
          <div
            className="oq-sheet"
            role="dialog"
            aria-modal="true"
            aria-label={`Confirmar canje: ${sel.title}`}
            onClick={(e) => e.stopPropagation()}
          >
            <div className="oq-sheet-handle" />
            <div style={{ display: 'flex', alignItems: 'center', gap: 12 }}>
              <BrandTile brand={brand} size={40} />
              <span className="oq-eyebrow" style={{ color: look.ink }}>Confirmar canje · {BRANDS[brand].name}</span>
            </div>
            <h2 className="oq-h2" style={{ fontSize: 26, marginTop: 12 }}>{sel.title}</h2>
            <div className="oq-divided" style={{ marginTop: 14 }}>
              <div className="oq-line">
                <span className="oq-muted">Tienes</span>
                <span style={{ fontWeight: 700 }}>{fmtN(balance)} pts</span>
              </div>
              <div className="oq-line">
                <span className="oq-muted">Pagas</span>
                <span style={{ fontWeight: 800 }}>− {fmtN(sel.cost)} pts</span>
              </div>
              <div className="oq-line">
                <span className="oq-muted">Te quedan</span>
                <span style={{ fontWeight: 800, color: look.ink }}>{fmtN(balance - sel.cost)} pts</span>
              </div>
            </div>
            {error && <p style={{ marginTop: 14, fontSize: 15, color: 'var(--violet-700)', fontWeight: 600 }}>{error}</p>}
            <button className="btn btn-primary btn-lg" style={{ marginTop: 18 }} onClick={() => void confirm()} disabled={confirming}>
              {confirming ? <CircleNotch weight="bold" size={22} className="oq-spin" /> : <Gift weight="bold" size={22} />}
              {confirming ? 'Confirmando…' : 'Confirmar canje'}
            </button>
            <button className="btn btn-ghost btn-lg" style={{ marginTop: 6 }} disabled={confirming} onClick={() => setSheet(null)}>
              Cancelar
            </button>
          </div>
        </div>
      )}
    </>
  );
}
