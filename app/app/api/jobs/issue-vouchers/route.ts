// Disparado por un cron (cada hora). Protegido con JOB_SECRET.
import { timingSafeEqual } from 'node:crypto';
import { env } from '@/lib/server/env';
import { runIssueVouchers } from '@/lib/server/jobs/issueVouchers';
import { errorResponse, HttpError } from '@/lib/server/session';

export async function POST(request: Request) {
  try {
    const got = Buffer.from(request.headers.get('authorization')?.replace(/^Bearer /, '') ?? '');
    const want = Buffer.from(env.jobSecret());
    if (got.length !== want.length || !timingSafeEqual(got, want)) throw new HttpError(401, 'unauthorized', 'No autorizado');
    return Response.json(await runIssueVouchers());
  } catch (e) {
    return errorResponse(e);
  }
}
