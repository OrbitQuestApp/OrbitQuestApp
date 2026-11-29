import { defineConfig } from 'drizzle-kit';

process.loadEnvFile?.('.env');

export default defineConfig({
  dialect: 'postgresql',
  schema: './lib/server/db/schema.ts',
  out: './drizzle',
  dbCredentials: {
    url: process.env.POSTGRES_URL!,
    ssl: /@(localhost|127\.0\.0\.1)[:/]/.test(process.env.POSTGRES_URL ?? '') ? false : 'require',
  },
});
