import { existsSync } from 'node:fs';
// Aplica las migraciones de ./drizzle a POSTGRES_URL. Uso: npx tsx scripts/db-migrate.ts
import { drizzle } from 'drizzle-orm/postgres-js';
import { migrate } from 'drizzle-orm/postgres-js/migrator';
import postgres from 'postgres';

// En local lee app/.env; en Render las variables vienen del entorno.
if (existsSync('.env')) process.loadEnvFile('.env');
const url = process.env.POSTGRES_URL;
if (!url) throw new Error('Falta POSTGRES_URL');
const local = /@(localhost|127\.0\.0\.1)[:/]/.test(url);
const sql = postgres(url, { max: 1, prepare: false, ssl: local ? false : 'require' });
await migrate(drizzle(sql), { migrationsFolder: './drizzle' });
const tables = await sql`select table_name from information_schema.tables where table_schema = 'public' order by 1`;
console.log('Migraciones aplicadas. Tablas:', tables.map((t) => t.table_name).join(', '));
await sql.end();
