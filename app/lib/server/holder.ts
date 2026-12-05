// Identificador opaco del usuario en un programa: sha256(userId ‖ sal).
// La sal es distinta por programa, así que no se puede cruzar entre marcas.
import { createHash, randomBytes } from 'node:crypto';
import { and, eq } from 'drizzle-orm';
import { db, schema } from './db';

type Db = Pick<typeof db, 'select' | 'insert'>;

export async function holderFor(tx: Db, userId: string, brand: string): Promise<Buffer> {
  await tx
    .insert(schema.programSalts)
    .values({ userId, brand, salt: randomBytes(32).toString('hex') })
    .onConflictDoNothing();
  const [row] = await tx
    .select({ salt: schema.programSalts.salt })
    .from(schema.programSalts)
    .where(and(eq(schema.programSalts.userId, userId), eq(schema.programSalts.brand, brand)));
  return createHash('sha256').update(userId).update(Buffer.from(row.salt, 'hex')).digest();
}

/** Campaña on-chain de un premio: sha256 del id del premio. */
export const campaignFor = (rewardId: string) => createHash('sha256').update(`reward:${rewardId}`).digest();
