'use client';

import { CircleNotch, DeviceMobile } from '@phosphor-icons/react';

// Anillos animados para "acerca tu celular" y para el voucher (violeta + azul de marca).
export function Rings({ size, reading = false }: { size: number; reading?: boolean }) {
  const dur = reading ? 1.1 : 2.6;
  const gap = reading ? 0.36 : 0.86;
  return (
    <div className="oq-rings" style={{ width: size, height: size }}>
      {[0, 1, 2].map((i) => (
        <div
          key={i}
          className="oq-ring"
          style={{
            width: size,
            height: size,
            borderColor: i === 1 ? 'var(--blue)' : 'var(--violet-300)',
            animationDuration: `${dur}s`,
            animationDelay: `${i * gap}s`,
          }}
        />
      ))}
      <div className={`oq-ring-core${reading ? ' is-reading' : ''}`} style={{ width: size * 0.38, height: size * 0.38 }}>
        {reading ? (
          <CircleNotch weight="bold" size={size * 0.15} className="oq-spin" />
        ) : (
          <DeviceMobile weight="bold" size={size * 0.15} />
        )}
      </div>
    </div>
  );
}
