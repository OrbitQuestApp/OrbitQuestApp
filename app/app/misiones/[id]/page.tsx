import { MissionDetailScreen } from '@/components/screens/MissionDetailScreen';
import { missionParams, resolveMission } from './params';

export function generateStaticParams() {
  return missionParams();
}

export default async function Page(props: PageProps<'/misiones/[id]'>) {
  const m = await resolveMission(props.params);
  return <MissionDetailScreen id={m.id} />;
}
