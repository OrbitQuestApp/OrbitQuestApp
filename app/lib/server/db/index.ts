import { drizzle } from 'drizzle-orm/postgres-js';
import postgres from 'postgres';
import * as schema from './schema';

// Una sola conexión por proceso (en dev, sobrevive al hot reload).
const g = globalThis as unknown as { __imSql?: ReturnType<typeof postgres> };
const url = process.env.POSTGRES_URL;
if (!url) throw new Error('Falta POSTGRES_URL en app/.env');
const local = /@(localhost|127\.0\.0\.1)[:/]/.test(url);
const client = g.__imSql ?? postgres(url, { max: 5, prepare: false, ssl: local ? false : 'require' });
if (process.env.NODE_ENV !== 'production') g.__imSql = client;

export const db = drizzle(client, { schema });
export { schema };
