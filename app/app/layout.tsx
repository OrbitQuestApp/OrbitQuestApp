import type { Metadata, Viewport } from 'next';
import { Manrope } from 'next/font/google';
import { Providers } from '@/components/Providers';
import './orbit.css';

const manrope = Manrope({
  variable: '--font-manrope',
  subsets: ['latin'],
});

export const metadata: Metadata = {
  title: 'OrbitQuest',
  description: 'Misiones, puntos y premios de las marcas que te gustan.',
};

export const viewport: Viewport = {
  width: 'device-width',
  initialScale: 1,
  themeColor: '#f6f7f9',
};

export default function RootLayout({ children }: LayoutProps<'/'>) {
  return (
    <html lang="es" className={manrope.variable}>
      <body>
        <div className="oq-shell">
          <Providers>{children}</Providers>
        </div>
      </body>
    </html>
  );
}
