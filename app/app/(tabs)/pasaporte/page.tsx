import type { Metadata } from 'next';
import { PassportScreen } from '@/components/screens/PassportScreen';

export const metadata: Metadata = { title: 'Pasaporte · OrbitQuest' };

export default function Page() {
  return <PassportScreen />;
}
