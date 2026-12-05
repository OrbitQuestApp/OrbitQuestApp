import { normalizeEmail, sendCode } from '@/lib/server/otp';
import { errorResponse } from '@/lib/server/session';

export async function POST(request: Request) {
  try {
    const body = (await request.json().catch(() => ({}))) as { email?: unknown };
    await sendCode(normalizeEmail(body.email));
    return Response.json({ ok: true });
  } catch (e) {
    return errorResponse(e);
  }
}
