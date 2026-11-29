// Variables de entorno del servidor. Nunca importar desde componentes cliente.
function req(name: string): string {
  const v = process.env[name];
  if (!v) throw new Error(`Falta la variable de entorno ${name} en app/.env`);
  return v;
}

export const env = {
  privyAppId: () => req('NEXT_PUBLIC_PRIVY_APP_ID'),
  privyAppSecret: () => req('PRIVY_APP_SECRET'),
  rpcUrl: () => process.env.RPC_URL ?? 'https://api.devnet.solana.com',
  relayerSecret: () => req('RELAYER_SECRET_KEY'),
  grantSecret: (brand: string) => req(`OQ_${brand.toUpperCase()}_GRANT_KEY`),
};
