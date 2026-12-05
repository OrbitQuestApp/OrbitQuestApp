// Job de emisión (claude.md §3.4): registra on-chain, en lotes por programa,
// los vales creados desde la última corrida. Emitir en lote evita que la hora
// de la transacción delate la hora del canje.
import { asc, eq, inArray } from 'drizzle-orm';
import { PROGRAM_IDS } from '@/lib/chain/programs';
import type { BrandKey } from '@/lib/data';
import { issueVouchers } from '../chain';
import { db, schema } from '../db';
import { env } from '../env';
import { campaignFor, holderFor } from '../holder';

const BATCH = 50;

export async function runIssueVouchers() {
  if (!env.chainEnabled()) return { skipped: 'chain_disabled' as const };

  const pending = await db
    .select()
    .from(schema.vouchers)
    .where(eq(schema.vouchers.chainStatus, 'pending'))
    .orderBy(asc(schema.vouchers.createdAt))
    .limit(500);

  const byBrand = new Map<string, typeof pending>();
  for (const v of pending) byBrand.set(v.brand, [...(byBrand.get(v.brand) ?? []), v]);

  let issued = 0;
  let failed = 0;
  for (const [brand, rows] of byBrand) {
    for (let i = 0; i < rows.length; i += BATCH) {
      const batch = rows.slice(i, i + BATCH);
      try {
        const items = await Promise.all(
          batch.map(async (v) => ({
            holder: await holderFor(db, v.userId, v.brand),
            campaign: campaignFor(v.rewardId),
            expires_at: BigInt(Math.floor(v.expiresAt.getTime() / 1000)), // segundos, no milisegundos
          })),
        );
        const { ids, txHash } = await issueVouchers(PROGRAM_IDS[brand as BrandKey], items);
        await db.transaction(async (tx) => {
          for (const [j, v] of batch.entries()) {
            await tx
              .update(schema.vouchers)
              .set({ chainStatus: 'issued', onchainId: ids[j], issuedTx: txHash, chainError: null })
              .where(eq(schema.vouchers.id, v.id));
          }
        });
        issued += batch.length;
      } catch (e) {
        await db
          .update(schema.vouchers)
          .set({ chainStatus: 'failed', chainError: e instanceof Error ? e.message.slice(0, 500) : 'error' })
          .where(inArray(schema.vouchers.id, batch.map((v) => v.id)));
        failed += batch.length;
      }
    }
  }
  return { issued, failed };
}
