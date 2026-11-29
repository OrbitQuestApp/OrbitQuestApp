import type { Metadata } from 'next';
import { VoucherScreen } from '@/components/screens/VoucherScreen';

export const metadata: Metadata = { title: 'Canje listo · OrbitQuest' };

export default function Page() {
  return <VoucherScreen />;
}
