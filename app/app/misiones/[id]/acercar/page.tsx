import { NfcScreen } from '@/components/screens/NfcScreen';
import { missionParams, resolveMission } from '../params';

export function generateStaticParams() {
  return missionParams().filter(({ id }) => id === 'ruta');
}

export default async function Page(props: PageProps<'/misiones/[id]/acercar'>) {
  const m = await resolveMission(props.params);
  return <NfcScreen missionId={m.id} />;
}
