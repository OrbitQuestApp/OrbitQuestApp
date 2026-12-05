// Lado on-chain del backend: llama a oq_core con la cuenta del relayer,
// que firma y paga las comisiones. El usuario no firma nada.
import { contract, Keypair } from '@stellar/stellar-sdk';
import { env } from './env';

export type VoucherRequest = { holder: Buffer; campaign: Buffer; expires_at: bigint };

/** Métodos de oq_core que usa el backend (ver contracts/oq_core). */
type OqCore = {
  issue_vouchers(args: { program_id: number; items: VoucherRequest[] }): Promise<contract.AssembledTransaction<bigint[]>>;
  redeem(args: { voucher_id: bigint }): Promise<contract.AssembledTransaction<null>>;
};

let client: Promise<contract.Client & OqCore> | null = null;

function core() {
  client ??= (() => {
    const relayer = Keypair.fromSecret(env.relayerSecret());
    const networkPassphrase = env.networkPassphrase();
    return contract.Client.from<OqCore>({
      contractId: env.coreContractId(),
      rpcUrl: env.rpcUrl(),
      networkPassphrase,
      publicKey: relayer.publicKey(),
      ...contract.basicNodeSigner(relayer, networkPassphrase),
    });
  })();
  return client;
}

/** Emite un lote de vales (máx. 50) y devuelve sus ids on-chain, en orden, y el hash de la tx. */
export async function issueVouchers(programId: number, items: VoucherRequest[]) {
  const tx = await (await core()).issue_vouchers({ program_id: programId, items });
  const sent = await tx.signAndSend();
  return { ids: sent.result, txHash: sent.sendTransactionResponse?.hash ?? null };
}

/** Marca un vale como canjeado on-chain. */
export async function redeemVoucher(onchainId: bigint) {
  const tx = await (await core()).redeem({ voucher_id: onchainId });
  const sent = await tx.signAndSend();
  return { txHash: sent.sendTransactionResponse?.hash ?? null };
}
