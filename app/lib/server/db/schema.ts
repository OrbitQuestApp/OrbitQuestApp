// Esquema off-chain de OrbitQuest (04-formatos, 05-flujos). Nada de esto va on-chain.

import { bigint, index, integer, pgTable, primaryKey, text, timestamp, uuid } from 'drizzle-orm/pg-core';

export const users = pgTable('users', {
  id: uuid('id').primaryKey().defaultRandom(),
  privyUserId: text('privy_user_id').notNull().unique(),
  email: text('email'),
  displayName: text('display_name'),
  onboardedAt: timestamp('onboarded_at', { withTimezone: true }),
  createdAt: timestamp('created_at', { withTimezone: true }).notNull().defaultNow(),
});

/** Comunidades (marcas = programas) a las que se unió el usuario en el onboarding. */
export const memberships = pgTable(
  'memberships',
  {
    userId: uuid('user_id').notNull().references(() => users.id, { onDelete: 'cascade' }),
    brand: text('brand').notNull(),
    joinedAt: timestamp('joined_at', { withTimezone: true }).notNull().defaultNow(),
  },
  (t) => [primaryKey({ columns: [t.userId, t.brand] })],
);

/** Una sola wallet por usuario en el MVP (D30). */
export const userWallets = pgTable('user_wallets', {
  userId: uuid('user_id').primaryKey().references(() => users.id, { onDelete: 'cascade' }),
  privyUserId: text('privy_user_id').notNull().unique(),
  address: text('address').notNull().unique(),
  createdAt: timestamp('created_at', { withTimezone: true }).notNull().defaultNow(),
});

/** Ledger de puntos off-chain (F4): ganar suma, canjear resta. Por marca (= programa). */
export const pointsLedger = pgTable(
  'points_ledger',
  {
    id: uuid('id').primaryKey().defaultRandom(),
    userId: uuid('user_id').notNull().references(() => users.id, { onDelete: 'cascade' }),
    brand: text('brand').notNull(),
    delta: bigint('delta', { mode: 'number' }).notNull(),
    reason: text('reason').notNull(), // 'mission' | 'redeem'
    ref: text('ref'), // mission id o redemption id
    createdAt: timestamp('created_at', { withTimezone: true }).notNull().defaultNow(),
  },
  (t) => [index('points_ledger_user_brand').on(t.userId, t.brand)],
);

export const missionProgress = pgTable(
  'mission_progress',
  {
    userId: uuid('user_id').notNull().references(() => users.id, { onDelete: 'cascade' }),
    missionId: text('mission_id').notNull(),
    stepsDone: integer('steps_done').notNull().default(0),
    completedAt: timestamp('completed_at', { withTimezone: true }),
    updatedAt: timestamp('updated_at', { withTimezone: true }).notNull().defaultNow(),
  },
  (t) => [primaryKey({ columns: [t.userId, t.missionId] })],
);

/** Canjes (F4). `id` es el `redemption_id` que viaja en el evento `Redeemed`. */
export const redemptions = pgTable('redemptions', {
  id: uuid('id').primaryKey().defaultRandom(),
  userId: uuid('user_id').notNull().references(() => users.id, { onDelete: 'cascade' }),
  brand: text('brand').notNull(),
  rewardId: text('reward_id').notNull(),
  amount: integer('amount').notNull(),
  code: text('code').notNull(),
  status: text('status').notNull().default('pending'), // pending | confirmed | failed
  /** Mensaje de la transacción que armó el backend (base64): el usuario solo puede firmarlo, no cambiarlo (D8). */
  message: text('message').notNull(),
  signature: text('signature'),
  createdAt: timestamp('created_at', { withTimezone: true }).notNull().defaultNow(),
  confirmedAt: timestamp('confirmed_at', { withTimezone: true }),
});

