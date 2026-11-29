import type { Metadata } from 'next';
import { notFound } from 'next/navigation';
import { RedeemScreen } from '@/components/screens/RedeemScreen';
import { BRANDS, BRAND_KEYS, type BrandKey } from '@/lib/data';

export const metadata: Metadata = { title: 'Canjear · OrbitQuest' };

export function generateStaticParams() {
  return BRAND_KEYS.map((marca) => ({ marca }));
}

export default async function Page(props: PageProps<'/canjear/[marca]'>) {
  const { marca } = await props.params;
  if (!(marca in BRANDS)) notFound();
  return <RedeemScreen brand={marca as BrandKey} />;
}
