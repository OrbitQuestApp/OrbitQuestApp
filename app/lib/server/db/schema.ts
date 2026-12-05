// Esquema off-chain de OrbitQuest. On-chain solo van los vales (y, más adelante,
// las raíces diarias): ver claude.md §1.

import { bigint, index, integer, pgTable, primaryKey, text, timestamp, uuid } from 'drizzle-orm/pg-core';

export const users = pgTable('users', {
  id: uuid('id').primaryKey().defaultRandom(),
  email: text('email').notNull().unique(),
  displayName: text('display_name'),
  onboardedAt: timestamp('onboarded_at', { withTimezone: true }),
  createdAt: timestamp('created_at', { withTimezone: true }).notNull().defaultNow(),
});

/** Códigos de acceso por email (OTP). Solo se guarda el hash. */
export const loginCodes = pgTable(
  'login_codes',
  {
    id: uuid('id').primaryKey().defaultRandom(),
    email: text('email').notNull(),
    codeHash: text('code_hash').notNull(),
    attempts: integer('attempts').notNull().default(0),
    expiresAt: timestamp('expires_at', { withTimezone: true }).notNull(),
    usedAt: timestamp('used_at', { withTimezone: true }),
    createdAt: timestamp('created_at', { withTimezone: true }).notNull().defaultNow(),
  },
  (t) => [index('login_codes_email').on(t.email, t.createdAt)],
);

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

/** Sal por usuario y programa: holder = sha256(userId ‖ sal). Nunca sale del backend. */
export const programSalts = pgTable(
  'program_salts',
  {
    userId: uuid('user_id').notNull().references(() => users.id, { onDelete: 'cascade' }),
    brand: text('brand').notNull(),
    salt: text('salt').notNull(),
  },
  (t) => [primaryKey({ columns: [t.userId, t.brand] })],
);

/** Ledger de puntos off-chain: ganar suma, canjear resta. Por marca (= programa). */
export const pointsLedger = pgTable(
  'points_ledger',
  {
    id: uuid('id').primaryKey().defaultRandom(),
    userId: uuid('user_id').notNull().references(() => users.id, { onDelete: 'cascade' }),
    brand: text('brand').notNull(),
    delta: bigint('delta', { mode: 'number' }).notNull(),
    reason: text('reason').notNull(), // 'welcome' | 'mission' | 'redeem'
    ref: text('ref'), // mission id o voucher id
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

/**
 * Vales: se crean al canjear puntos por un premio. El job de emisión los
 * registra on-chain en lote (`issue_vouchers`) y guarda su id on-chain.
 */
export const vouchers = pgTable(
  'vouchers',
  {
    id: uuid('id').primaryKey().defaultRandom(),
    userId: uuid('user_id').notNull().references(() => users.id, { onDelete: 'cascade' }),
    brand: text('brand').notNull(),
    rewardId: text('reward_id').notNull(),
    cost: integer('cost').notNull(),
    code: text('code').notNull().unique(),
    status: text('status').notNull().default('active'), // active | redeemed
    expiresAt: timestamp('expires_at', { withTimezone: true }).notNull(),
    chainStatus: text('chain_status').notNull().default('pending'), // pending | issued | failed
    onchainId: bigint('onchain_id', { mode: 'bigint' }),
    issuedTx: text('issued_tx'),
    chainError: text('chain_error'),
    createdAt: timestamp('created_at', { withTimezone: true }).notNull().defaultNow(),
    redeemedAt: timestamp('redeemed_at', { withTimezone: true }),
  },
  (t) => [index('vouchers_user').on(t.userId, t.createdAt), index('vouchers_chain').on(t.chainStatus)],
);
