'use client';

// Estado de la app del usuario, servido por el backend (/api/*). La sesión va
// en una cookie httpOnly; el usuario nunca firma transacciones (las paga el relayer).

import { createContext, useCallback, useContext, useEffect, useMemo, useState } from 'react';
import type { BrandKey } from './data';

export type Voucher = { rewardId: string; code: string; left: number; expiresAt: string };

type MeState = {
  name: string | null;
  email: string | null;
  onboarded: boolean;
  communities: BrandKey[];
  balances: Record<BrandKey, number>;
  progress: Record<string, number>;
  done: Record<string, boolean>;
  missionsCount: number;
  xp: number;
};

type Store = MeState & {
  ready: boolean;
  error: string | null;
  total: number;
  voucher: Voucher | null;
  /** Registra la estación/publicación `stepIndex`. Devuelve true si completa la misión. */
  completeStep: (missionId: string, stepIndex: number) => Promise<boolean>;
  /** Canjea un premio: descuenta los puntos y crea el vale. */
  redeem: (rewardId: string) => Promise<Voucher>;
  refresh: () => Promise<void>;
  /** Verificación pendiente: la crea un toque NFC o "Ya publiqué"; la consume /verificando. */
  pendingVerify: { missionId: string; stepIndex: number } | null;
  beginVerify: (missionId: string) => void;
  clearVerify: () => void;
  /** Guarda el onboarding (nombre + comunidades). */
  onboard: (name: string, communities: BrandKey[]) => Promise<void>;
};

const EMPTY: MeState = {
  name: null,
  email: null,
  onboarded: false,
  communities: [],
  xp: 0,
  balances: { ct: 0, cs: 0, up: 0 },
  progress: {},
  done: {},
  missionsCount: 0,
};

const Ctx = createContext<Store | null>(null);

export function StoreProvider({ children, onUnauthorized }: { children: React.ReactNode; onUnauthorized: () => void }) {
  const [me, setMe] = useState<MeState>(EMPTY);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [voucher, setVoucher] = useState<Voucher | null>(null);
  const [pendingVerify, setPendingVerify] = useState<Store['pendingVerify']>(null);

  const api = useCallback(
    async <T,>(path: string, init?: { method?: string; body?: unknown }): Promise<T> => {
      const res = await fetch(path, {
        method: init?.method ?? 'GET',
        headers: init?.body ? { 'Content-Type': 'application/json' } : undefined,
        body: init?.body ? JSON.stringify(init.body) : undefined,
      });
      const data = await res.json().catch(() => ({}));
      if (res.status === 401) onUnauthorized();
      if (!res.ok) {
        const err = new Error(data.message ?? `Error ${res.status}`) as Error & { code?: string };
        err.code = data.error;
        throw err;
      }
      return data as T;
    },
    [onUnauthorized],
  );

  const refresh = useCallback(async () => {
    try {
      setMe(await api<MeState>('/api/me'));
      setError(null);
      setReady(true);
    } catch (e) {
      setError((e as Error).message);
    }
  }, [api]);

  useEffect(() => {
    // Carga inicial desde la API: actualizar estado aquí es justamente sincronizar con un sistema externo.
    // eslint-disable-next-line react-hooks/set-state-in-effect
    void refresh();
  }, [refresh]);

  const completeStep = useCallback(
    async (missionId: string, stepIndex: number) => {
      const r = await api<{ completes: boolean; state: MeState }>(`/api/missions/${missionId}/step`, {
        method: 'POST',
        body: { stepIndex },
      });
      setMe(r.state);
      return r.completes;
    },
    [api],
  );

  const redeem = useCallback(
    async (rewardId: string) => {
      const v = await api<Voucher>('/api/redeem', { method: 'POST', body: { rewardId } });
      setVoucher(v);
      void refresh();
      return v;
    },
    [api, refresh],
  );

  const onboard = useCallback(
    async (name: string, communities: BrandKey[]) => {
      setMe(await api<MeState>('/api/onboarding', { method: 'POST', body: { name, communities } }));
    },
    [api],
  );

  const beginVerify = useCallback(
    (missionId: string) => setPendingVerify({ missionId, stepIndex: me.progress[missionId] ?? 0 }),
    [me.progress],
  );
  const clearVerify = useCallback(() => setPendingVerify(null), []);

  const value = useMemo<Store>(
    () => ({
      ...me,
      ready,
      error,
      total: me.communities.reduce((n, b) => n + me.balances[b], 0),
      voucher,
      completeStep,
      redeem,
      refresh,
      onboard,
      pendingVerify,
      beginVerify,
      clearVerify,
    }),
    [me, ready, error, voucher, completeStep, redeem, refresh, onboard, pendingVerify, beginVerify, clearVerify],
  );
  return <Ctx.Provider value={value}>{children}</Ctx.Provider>;
}

export function useStore() {
  const v = useContext(Ctx);
  if (!v) throw new Error('useStore fuera de <StoreProvider>');
  return v;
}
