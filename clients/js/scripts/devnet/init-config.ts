// init_config en devnet. Lo firma el upgrade authority (la keypair de la CLI).
// En devnet el admin es esa misma llave; en mainnet será el multisig Squads.
import { address, getProgramDerivedAddress, getAddressEncoder } from '@solana/kit';
import { fetchMaybeConfig, findConfigPda, getInitConfigInstructionAsync, OQ_CORE_PROGRAM_ADDRESS } from '../../src/generated';
import { loadKeypair, rpc, send } from './lib';

const BPF_UPGRADEABLE = address('BPFLoaderUpgradeab1e11111111111111111111111');

const deployer = await loadKeypair();
const [configPda] = await findConfigPda();
const existing = await fetchMaybeConfig(rpc, configPda);
if (existing.exists) {
  console.log('Config ya existe:', configPda, '· admin', existing.data.admin);
  process.exit(0);
}

const [programData] = await getProgramDerivedAddress({
  programAddress: BPF_UPGRADEABLE,
  seeds: [getAddressEncoder().encode(OQ_CORE_PROGRAM_ADDRESS)],
});

const ix = await getInitConfigInstructionAsync({ payer: deployer, programData, admin: deployer.address });
const sig = await send(deployer, [ix]);
const config = await fetchMaybeConfig(rpc, configPda);
console.log('init_config OK', sig);
console.log('Config', configPda, config.exists ? config.data : '(no encontrada)');
