'use client';

import { usePrivy } from '@privy-io/react-auth';
import { CircleNotch, EnvelopeSimple, GoogleLogo } from '@phosphor-icons/react';
import { PinLogo, Trail } from '@/components/brand';

/** Muestra el login de Privy hasta que haya sesión. */
export function AuthGate({ children }: { children: React.ReactNode }) {
  const { ready, authenticated, login } = usePrivy();

  if (!ready) {
    return (
      <div className="oq-page oq-page--full" style={{ alignItems: 'center', justifyContent: 'center' }}>
        <PinLogo size={64} />
        <CircleNotch weight="bold" size={28} className="oq-spin" color="var(--violet)" style={{ marginTop: 24 }} />
      </div>
    );
  }

  if (authenticated) return <>{children}</>;

  return (
    <div className="oq-page oq-page--full" style={{ background: 'var(--violet)', color: 'var(--white)', padding: '48px 24px 32px' }}>
      <div style={{ flex: 1, display: 'flex', flexDirection: 'column', justifyContent: 'center' }}>
        <PinLogo size={84} tone="white" />
        <h1 className="oq-h1" style={{ fontSize: 46, marginTop: 28 }}>OrbitQuest</h1>
        <p style={{ fontSize: 19, marginTop: 10, color: 'rgb(255 255 255 / 0.85)', maxWidth: 320 }}>
          Misiones, puntos y premios de las marcas que te gustan.
        </p>
        <div style={{ marginTop: 32 }}>
          <Trail width={260} light />
        </div>
      </div>
      <button className="btn btn-lg" style={{ background: 'var(--white)', color: 'var(--violet-700)' }} onClick={() => login()}>
        <EnvelopeSimple weight="bold" size={22} />
        Entrar con email
        <span style={{ opacity: 0.5 }}>·</span>
        <GoogleLogo weight="bold" size={22} />
      </button>
      <p style={{ marginTop: 14, fontSize: 14, textAlign: 'center', color: 'rgb(255 255 255 / 0.75)' }}>
        Sin contraseñas ni instalaciones. Participar es gratis.
      </p>
    </div>
  );
}
