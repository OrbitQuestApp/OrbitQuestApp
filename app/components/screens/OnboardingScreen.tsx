'use client';

import { useState } from 'react';
import {
  ArrowLeft, ArrowRight, Check, CircleNotch, Coffee, ContactlessPayment, Gift, GraduationCap, Martini, Star,
  type Icon,
} from '@phosphor-icons/react';
import { PinLogo, Trail } from '@/components/brand';
import { BRANDS, BRAND_KEYS, type BrandKey } from '@/lib/data';
import { useStore } from '@/lib/store';

const BRAND_ICON: Record<BrandKey, { Icon: Icon; tile: string }> = {
  ct: { Icon: Coffee, tile: 'oq-tile--blue' },
  cs: { Icon: Martini, tile: 'oq-tile--violet' },
  up: { Icon: GraduationCap, tile: 'oq-tile--ink' },
};

const HOW = [
  { Icon: ContactlessPayment, tile: 'oq-tile--blue', title: 'Completa misiones', text: 'Acerca tu celular en las estaciones, publica o participa en actividades de tus comunidades.' },
  { Icon: Star, tile: 'oq-tile--violet', title: 'Suma puntos y sube de nivel', text: 'Cada marca tiene sus propios puntos. Tu pasaporte guarda tus insignias.' },
  { Icon: Gift, tile: 'oq-tile--ink', title: 'Canjea premios', text: 'Usa tus puntos en la marca que los dio. Muestras el código en caja y listo.' },
];

const STEPS = 3;

/** Onboarding del primer ingreso: nombre → comunidades → cómo funciona. */
export function OnboardingScreen() {
  const { onboard, email } = useStore();
  const [step, setStep] = useState(0);
  const [name, setName] = useState('');
  const [picked, setPicked] = useState<BrandKey[]>([]);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const cleanName = name.trim().replace(/\s+/g, ' ');
  const canNext = step === 0 ? cleanName.length >= 2 && cleanName.length <= 40 : step === 1 ? picked.length > 0 : true;

  const toggle = (b: BrandKey) =>
    setPicked((p) => (p.includes(b) ? p.filter((x) => x !== b) : [...p, b]));

  const next = async () => {
    if (!canNext || saving) return;
    if (step < STEPS - 1) return setStep(step + 1);
    setSaving(true);
    setError(null);
    try {
      await onboard(cleanName, picked);
    } catch (e) {
      setError((e as Error).message);
      setSaving(false);
    }
  };

  return (
    <div className="oq-page oq-page--full">
      {/* encabezado: volver + progreso */}
      <div className="oq-row">
        {step > 0 ? (
          <button className="btn btn-outline btn-circle" onClick={() => setStep(step - 1)} aria-label="Volver" disabled={saving}>
            <ArrowLeft weight="bold" size={22} />
          </button>
        ) : (
          <PinLogo size={36} />
        )}
        <span className="oq-muted" style={{ fontWeight: 700 }}>
          Paso {step + 1} de {STEPS}
        </span>
      </div>
      <div className="oq-steps" role="progressbar" aria-valuemin={1} aria-valuemax={STEPS} aria-valuenow={step + 1}>
        {Array.from({ length: STEPS }, (_, i) => (
          <span key={i} className={i <= step ? 'is-on' : ''} />
        ))}
      </div>

      {step === 0 && (
        <section className="oq-step-body">
          <h1 className="oq-h1">¡Hola! ¿Cómo te llamamos?</h1>
          <p className="oq-muted" style={{ fontSize: 17, marginTop: 10 }}>
            Es el nombre que verás en tu pasaporte.{email ? ` Entraste con ${email}.` : ''}
          </p>
          <label className="oq-field" style={{ marginTop: 28 }}>
            <span>Tu nombre</span>
            <input
              className="oq-input"
              value={name}
              onChange={(e) => setName(e.target.value)}
              onKeyDown={(e) => e.key === 'Enter' && void next()}
              placeholder="Ej. Valeria"
              autoComplete="given-name"
              maxLength={40}
              autoFocus
            />
          </label>
        </section>
      )}

      {step === 1 && (
        <section className="oq-step-body">
          <h1 className="oq-h1">Elige tus comunidades</h1>
          <p className="oq-muted" style={{ fontSize: 17, marginTop: 10 }}>
            Verás sus misiones y premios. Al unirte recibes un bono de bienvenida.
          </p>
          <div className="oq-stack" style={{ marginTop: 22 }}>
            {BRAND_KEYS.map((b) => {
              const on = picked.includes(b);
              const { Icon, tile } = BRAND_ICON[b];
              return (
                <button
                  key={b}
                  className={`card oq-pick${on ? ' is-on' : ''}`}
                  aria-pressed={on}
                  onClick={() => toggle(b)}
                >
                  <span className={`oq-tile ${tile}`}><Icon weight="bold" size={26} /></span>
                  <span style={{ flex: 1, minWidth: 0, textAlign: 'left' }}>
                    <span className="card-title" style={{ display: 'block' }}>{BRANDS[b].name}</span>
                    <span className="oq-muted" style={{ fontSize: 14 }}>{BRANDS[b].about}</span>
                  </span>
                  <span className="oq-pick-check">{on && <Check weight="bold" size={16} />}</span>
                </button>
              );
            })}
          </div>
        </section>
      )}

      {step === 2 && (
        <section className="oq-step-body">
          <h1 className="oq-h1">Así funciona, {cleanName.split(' ')[0]}</h1>
          <div style={{ margin: '14px 0 4px' }}>
            <Trail width={240} />
          </div>
          <div className="oq-stack">
            {HOW.map(({ Icon, tile, title, text }) => (
              <div key={title} className="card" style={{ flexDirection: 'row', gap: 14, alignItems: 'flex-start' }}>
                <span className={`oq-tile ${tile}`}><Icon weight="bold" size={24} /></span>
                <div>
                  <div className="card-title">{title}</div>
                  <p className="oq-muted" style={{ fontSize: 15, marginTop: 2 }}>{text}</p>
                </div>
              </div>
            ))}
          </div>
        </section>
      )}

      <div className="oq-spacer" />
      {error && <p style={{ color: 'var(--violet-700)', fontWeight: 600, marginBottom: 10 }}>{error}</p>}
      <button className="btn btn-primary btn-lg" style={{ marginTop: 20 }} disabled={!canNext || saving} onClick={() => void next()}>
        {saving ? <CircleNotch weight="bold" size={22} className="oq-spin" /> : null}
        {step < STEPS - 1 ? 'Continuar' : saving ? 'Preparando tu pasaporte…' : 'Empezar'}
        {!saving && <ArrowRight weight="bold" size={20} />}
      </button>
    </div>
  );
}
