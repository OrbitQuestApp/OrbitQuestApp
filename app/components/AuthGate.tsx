'use client';

import { createContext, useCallback, useContext, useEffect, useState } from 'react';
import { ArrowLeft, CircleNotch, EnvelopeSimple } from '@phosphor-icons/react';
import { PinLogo, Trail } from '@/components/brand';

type Status = 'checking' | 'out' | 'in';

const AuthCtx = createContext<{ logout: () => Promise<void> } | null>(null);

/** Cierra la sesión desde cualquier pantalla. */
export function useAuth() {
  const v = useContext(AuthCtx);
  if (!v) throw new Error('useAuth fuera de <AuthGate>');
  return v;
}

async function post(path: string, body?: unknown) {
  const res = await fetch(path, {
    method: 'POST',
    headers: body ? { 'Content-Type': 'application/json' } : undefined,
    body: body ? JSON.stringify(body) : undefined,
  });
  const data = await res.json().catch(() => ({}));
  if (!res.ok) throw new Error(data.message ?? `Error ${res.status}`);
  return data;
}

/** Muestra el login por email hasta que haya sesión. */
export function AuthGate({ children }: { children: (onUnauthorized: () => void) => React.ReactNode }) {
  const [status, setStatus] = useState<Status>('checking');

  useEffect(() => {
    // Comprueba si ya hay una sesión (cookie httpOnly) al abrir la app.
    fetch('/api/me')
      .then((r) => setStatus(r.status === 401 ? 'out' : 'in'))
      .catch(() => setStatus('out'));
  }, []);

  const onUnauthorized = useCallback(() => setStatus('out'), []);
  const logout = useCallback(async () => {
    await post('/api/auth/logout').catch(() => {});
    setStatus('out');
  }, []);

  if (status === 'checking') {
    return (
      <div className="oq-page oq-page--full" style={{ alignItems: 'center', justifyContent: 'center' }}>
        <PinLogo size={64} />
        <CircleNotch weight="bold" size={28} className="oq-spin" color="var(--violet)" style={{ marginTop: 24 }} />
      </div>
    );
  }

  if (status === 'out') return <LoginScreen onDone={() => setStatus('in')} />;

  return <AuthCtx.Provider value={{ logout }}>{children(onUnauthorized)}</AuthCtx.Provider>;
}

function LoginScreen({ onDone }: { onDone: () => void }) {
  const [step, setStep] = useState<'email' | 'code'>('email');
  const [email, setEmail] = useState('');
  const [code, setCode] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const run = async (fn: () => Promise<void>) => {
    setBusy(true);
    setError(null);
    try {
      await fn();
    } catch (e) {
      setError((e as Error).message);
    } finally {
      setBusy(false);
    }
  };

  const requestCode = () =>
    run(async () => {
      await post('/api/auth/code', { email });
      setCode('');
      setStep('code');
    });

  const verify = () =>
    run(async () => {
      await post('/api/auth/verify', { email, code });
      onDone();
    });

  const input: React.CSSProperties = {
    width: '100%', padding: '16px 18px', borderRadius: 16, border: 'none', fontSize: 18,
    fontFamily: 'inherit', color: 'var(--ink)', background: 'var(--white)',
  };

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

      <form
        onSubmit={(e) => {
          e.preventDefault();
          if (!busy) void (step === 'email' ? requestCode() : verify());
        }}
        style={{ display: 'flex', flexDirection: 'column', gap: 12 }}
      >
        {step === 'email' ? (
          <input
            style={input}
            type="email"
            inputMode="email"
            autoComplete="email"
            placeholder="tu@email.com"
            aria-label="Tu email"
            value={email}
            onChange={(e) => setEmail(e.target.value)}
            required
          />
        ) : (
          <>
            <p style={{ fontSize: 15, color: 'rgb(255 255 255 / 0.85)' }}>
              Te enviamos un código de 6 dígitos a <b>{email}</b>.
            </p>
            <input
              style={{ ...input, letterSpacing: '0.4em', textAlign: 'center', fontWeight: 800 }}
              inputMode="numeric"
              autoComplete="one-time-code"
              placeholder="000000"
              aria-label="Código de 6 dígitos"
              maxLength={6}
              value={code}
              onChange={(e) => setCode(e.target.value.replace(/\D/g, ''))}
              autoFocus
              required
            />
          </>
        )}

        {error && <p role="alert" style={{ fontSize: 15, fontWeight: 700, color: 'var(--white)' }}>{error}</p>}

        <button className="btn btn-lg" type="submit" disabled={busy} style={{ background: 'var(--white)', color: 'var(--violet-700)' }}>
          {busy ? <CircleNotch weight="bold" size={22} className="oq-spin" /> : <EnvelopeSimple weight="bold" size={22} />}
          {step === 'email' ? 'Recibir código' : 'Entrar'}
        </button>
        {step === 'code' && (
          <button type="button" className="btn btn-ghost" style={{ color: 'var(--white)' }} disabled={busy} onClick={() => setStep('email')}>
            <ArrowLeft weight="bold" size={18} />
            Cambiar email
          </button>
        )}
      </form>
      <p style={{ marginTop: 14, fontSize: 14, textAlign: 'center', color: 'rgb(255 255 255 / 0.75)' }}>
        Sin contraseñas ni instalaciones. Participar es gratis.
      </p>
    </div>
  );
}
