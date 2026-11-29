import { errorResponse, requireUser } from '@/lib/server/session';
import { meState } from '@/lib/server/state';

export async function GET(request: Request) {
  try {
    const user = await requireUser(request);
    return Response.json(await meState(user));
  } catch (e) {
    return errorResponse(e);
  }
}
