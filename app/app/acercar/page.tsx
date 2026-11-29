import type { Metadata } from 'next';
import { NfcScreen } from '@/components/screens/NfcScreen';

export const metadata: Metadata = { title: 'Acercar · OrbitQuest' };

export default function Page() {
  return <NfcScreen />;
}
