'use client';

import { Coffee, GraduationCap, Martini, type Icon } from '@phosphor-icons/react';
import { REWARDS, type BrandKey, type Reward } from '@/lib/data';

/** Identidad visual de cada comunidad: icono, baldosa y tonos. */
export const BRAND_LOOK: Record<BrandKey, { Icon: Icon; tile: string; soft: string; ink: string; bar: string }> = {
  ct: { Icon: Coffee, tile: 'oq-tile--blue', soft: 'var(--blue-50)', ink: 'var(--blue-700)', bar: 'var(--blue)' },
  cs: { Icon: Martini, tile: 'oq-tile--violet', soft: 'var(--violet-50)', ink: 'var(--violet-700)', bar: 'var(--violet)' },
  up: { Icon: GraduationCap, tile: 'oq-tile--ink', soft: 'var(--bg)', ink: 'var(--ink-2)', bar: 'var(--ink)' },
};

export function BrandTile({ brand, size = 48 }: { brand: BrandKey; size?: number }) {
  const { Icon, tile } = BRAND_LOOK[brand];
  return (
    <span className={`oq-tile ${tile}`} style={{ width: size, height: size }}>
      <Icon weight="bold" size={size * 0.54} />
    </span>
  );
}

/** Premios de una marca, ordenados por costo. */
export function rewardsOf(brand: BrandKey): Reward[] {
  return REWARDS.filter((r) => r.key === brand).sort((a, b) => a.cost - b.cost);
}

/**
 * Qué decirle al usuario sobre su saldo en una marca: cuántos premios puede
 * canjear ya y cuánto le falta para el siguiente.
 */
export function rewardOutlook(brand: BrandKey, balance: number) {
  const list = rewardsOf(brand);
  const affordable = list.filter((r) => r.cost <= balance);
  const next = list.find((r) => r.cost > balance) ?? null;
  return {
    total: list.length,
    affordable: affordable.length,
    next,
    /** Avance hacia el siguiente premio (1 si ya alcanza para todos). */
    progress: next ? Math.min(balance / next.cost, 1) : list.length ? 1 : 0,
  };
}
