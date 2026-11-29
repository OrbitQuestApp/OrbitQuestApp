import { drizzle } from 'drizzle-orm/postgres-js';
import postgres from 'postgres';
import * as schema from './schema';

// Una sola conexión por proceso (en dev, sobrevive al hot reload).
const g = globalThis as unknown as { __oqSql?: ReturnType<typeof postgres> };
const url = process.env.POSTGRES_URL;
if (!url) throw new Error('Falta POSTGRES_URL en app/.env');
const local = /@(localhost|127\.0\.0\.1)[:/]/.test(url);
const client = g.__oqSql ?? postgres(url, { max: 5, prepare: false, ssl: local ? false : 'require' });
if (process.env.NODE_ENV !== 'production') g.__oqSql = client;

export const db = drizzle(client, { schema });
export { schema };
