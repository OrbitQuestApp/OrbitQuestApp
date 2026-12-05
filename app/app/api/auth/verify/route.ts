import { normalizeEmail, verifyCode } from '@/lib/server/otp';
import { errorResponse, sessionCookie } from '@/lib/server/session';

export async function POST(request: Request) {
  try {
    const body = (await request.json().catch(() => ({}))) as { email?: unknown; code?: unknown };
    const userId = await verifyCode(normalizeEmail(body.email), body.code);
    return Response.json({ ok: true }, { headers: { 'Set-Cookie': await sessionCookie(userId) } });
  } catch (e) {
    return errorResponse(e);
  }
}
