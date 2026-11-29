'use client';

import { CircleNotch } from '@phosphor-icons/react';
import { PinLogo } from '@/components/brand';
import { OnboardingScreen } from '@/components/screens/OnboardingScreen';
import { useStore } from '@/lib/store';

/** Hasta que la cuenta esté lista muestra la carga; si falta el onboarding, lo muestra. */
export function OnboardingGate({ children }: { children: React.ReactNode }) {
  const { ready, onboarded, error, refresh } = useStore();

  if (!ready) {
    return (
      <div className="oq-page oq-page--full" style={{ alignItems: 'center', justifyContent: 'center', textAlign: 'center', gap: 18 }}>
        <PinLogo size={64} />
        {error ? (
          <>
            <p style={{ fontWeight: 700 }}>No pudimos cargar tu cuenta</p>
            <p className="oq-muted">{error}</p>
            <button className="btn btn-primary" onClick={() => void refresh()}>Reintentar</button>
          </>
        ) : (
          <>
            <CircleNotch weight="bold" size={28} className="oq-spin" color="var(--violet)" />
            <p className="oq-muted">Preparando tu cuenta…</p>
          </>
        )}
      </div>
    );
  }
  if (!onboarded) return <OnboardingScreen />;
  return <>{children}</>;
}
