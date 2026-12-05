import type { Metadata } from 'next';
import { RedeemScreen } from '@/components/screens/RedeemScreen';

export const metadata: Metadata = { title: 'Canjear · OrbitQuest' };

export default function Page() {
  return <RedeemScreen />;
}
