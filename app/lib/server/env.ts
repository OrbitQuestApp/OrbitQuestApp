// Variables de entorno del servidor. Nunca importar desde componentes cliente.
function req(name: string): string {
  const v = process.env[name];
  if (!v) throw new Error(`Falta la variable de entorno ${name} en app/.env`);
  return v;
}

export const env = {
  sessionSecret: () => req('SESSION_SECRET'),
  jobSecret: () => req('JOB_SECRET'),
  /** La cadena es opcional: sin OQ_CORE_ID los vales quedan pendientes de emitir. */
  chainEnabled: () => !!process.env.OQ_CORE_ID && !!process.env.RELAYER_SECRET_KEY,
  coreContractId: () => req('OQ_CORE_ID'),
  relayerSecret: () => req('RELAYER_SECRET_KEY'),
  rpcUrl: () => process.env.STELLAR_RPC_URL ?? 'https://soroban-testnet.stellar.org',
  networkPassphrase: () => process.env.STELLAR_NETWORK_PASSPHRASE ?? 'Test SDF Network ; September 2015',
};
