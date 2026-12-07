// Envío de emails transaccionales con Resend (API HTTP, sin SDK).
import { env } from './env';

export class EmailError extends Error {}

export async function sendEmail(args: { to: string; subject: string; html: string; text: string }) {
  const res = await fetch('https://api.resend.com/emails', {
    method: 'POST',
    headers: { Authorization: `Bearer ${env.resendApiKey()}`, 'Content-Type': 'application/json' },
    body: JSON.stringify({ from: env.emailFrom(), to: [args.to], subject: args.subject, html: args.html, text: args.text }),
  });
  if (!res.ok) {
    const body = (await res.json().catch(() => ({}))) as { name?: string; message?: string };
    throw new EmailError(`Resend respondió ${res.status}: ${body.name ?? ''} ${body.message ?? ''}`.trim());
  }
}

/** Email con el código de acceso. */
export function loginCodeEmail(code: string) {
  const text = `Tu código de acceso a OrbitQuest es ${code}.\n\nVence en 10 minutos. Si no lo pediste, ignora este correo.`;
  const html = `<!doctype html><html lang="es"><body style="margin:0;padding:32px 16px;background:#f6f7f9;font-family:Arial,Helvetica,sans-serif;color:#1d1b26">
<table role="presentation" width="100%" cellspacing="0" cellpadding="0"><tr><td align="center">
<table role="presentation" width="100%" style="max-width:420px;background:#ffffff;border-radius:16px;padding:32px" cellspacing="0" cellpadding="0">
<tr><td style="font-size:20px;font-weight:800;color:#7552cc">OrbitQuest</td></tr>
<tr><td style="padding-top:20px;font-size:16px">Tu código de acceso es:</td></tr>
<tr><td style="padding:16px 0;font-size:40px;font-weight:800;letter-spacing:8px">${code}</td></tr>
<tr><td style="font-size:14px;color:#6b6878">Vence en 10 minutos. Si no lo pediste, ignora este correo.</td></tr>
</table></td></tr></table></body></html>`;
  return { subject: `${code} es tu código de OrbitQuest`, html, text };
}
