'use client';

// Estado de la app del usuario, servido por el backend (/api/*). Las acciones
// llaman a la API; el canje además pide la firma de la wallet Privy del usuario.

import { createContext, useCallback, useContext, useEffect, useMemo, useState } from 'react';
import { usePrivy } from '@privy-io/react-auth';
import { useSignTransaction, useWallets } from '@privy-io/react-auth/solana';
import type { BrandKey } from './data';

export type Voucher = { rewardId: string; code: string; left: number };

type MeState = {
  name: string | null;
  email: string | null;
  address: string;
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
  /** Canjea un premio: el backend arma la transacción, el usuario la firma y se envía. */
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
  address: '',
  onboarded: false,
  communities: [],
  xp: 0,
  balances: { ct: 0, cs: 0, up: 0 },
  progress: {},
  done: {},
  missionsCount: 0,
};

const Ctx = createContext<Store | null>(null);

const b64ToBytes = (s: string) => Uint8Array.from(atob(s), (c) => c.charCodeAt(0));
const bytesToB64 = (b: Uint8Array) => btoa(String.fromCharCode(...b));

export function StoreProvider({ children }: { children: React.ReactNode }) {
  const { authenticated, getAccessToken } = usePrivy();
  const { wallets } = useWallets();
  const { signTransaction } = useSignTransaction();
  const [me, setMe] = useState<MeState>(EMPTY);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [voucher, setVoucher] = useState<Voucher | null>(null);
  const [pendingVerify, setPendingVerify] = useState<Store['pendingVerify']>(null);

  const api = useCallback(
    async <T,>(path: string, init?: { method?: string; body?: unknown }): Promise<T> => {
      const token = await getAccessToken();
      const res = await fetch(path, {
        method: init?.method ?? 'GET',
        headers: { Authorization: `Bearer ${token}`, ...(init?.body ? { 'Content-Type': 'application/json' } : {}) },
        body: init?.body ? JSON.stringify(init.body) : undefined,
      });
      const data = await res.json().catch(() => ({}));
      if (!res.ok) {
        const err = new Error(data.message ?? `Error ${res.status}`) as Error & { code?: string };
        err.code = data.error;
        throw err;
      }
      return data as T;
    },
    [getAccessToken],
  );

  const refresh = useCallback(async () => {
    // En el primer ingreso la wallet puede tardar unos segundos en crearse.
    for (let attempt = 0; attempt < 10; attempt++) {
      try {
        setMe(await api<MeState>('/api/me'));
        setError(null);
        setReady(true);
        return;
      } catch (e) {
        if ((e as { code?: string }).code !== 'wallet_pending') {
          setError((e as Error).message);
          return;
        }
        await new Promise((r) => setTimeout(r, 1500));
      }
    }
    setError('No pudimos preparar tu cuenta. Intenta de nuevo en un momento.');
  }, [api]);

  useEffect(() => {
    if (!authenticated) return;
    // Carga inicial desde la API: actualizar estado aquí es justamente sincronizar con un sistema externo.
    // eslint-disable-next-line react-hooks/set-state-in-effect
    void refresh();
  }, [authenticated, refresh]);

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
      const wallet = wallets.find((w) => w.address === me.address);
      if (!wallet) throw new Error('Tu cuenta todavía no está lista para canjear');
      const prep = await api<{ redemptionId: string; transaction: string }>('/api/redeem/prepare', {
        method: 'POST',
        body: { rewardId },
      });
      const { signedTransaction } = await signTransaction({
        transaction: b64ToBytes(prep.transaction),
        wallet,
        chain: 'solana:devnet',
      });
      const done = await api<{ code: string; rewardId: string; left: number }>('/api/redeem/submit', {
        method: 'POST',
        body: { redemptionId: prep.redemptionId, transaction: bytesToB64(signedTransaction) },
      });
      const v = { rewardId: done.rewardId, code: done.code, left: done.left };
      setVoucher(v);
      void refresh();
      return v;
    },
    [api, me.address, refresh, signTransaction, wallets],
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
