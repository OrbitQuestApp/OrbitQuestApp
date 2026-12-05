import { VerifyScreen } from '@/components/screens/VerifyScreen';
import { missionParams, resolveMission } from '../params';

export function generateStaticParams() {
  return missionParams();
}

export default async function Page(props: PageProps<'/misiones/[id]/verificando'>) {
  const m = await resolveMission(props.params);
  return <VerifyScreen id={m.id} />;
}
