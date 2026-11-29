'use client';

import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { Compass, ContactlessPayment, Gift, IdentificationCard } from '@phosphor-icons/react';

const TABS = [
  { href: '/', label: 'Misiones', Icon: Compass },
  { href: '/acercar', label: 'Acercar', Icon: ContactlessPayment },
  { href: '/canjear', label: 'Canjear', Icon: Gift },
  { href: '/pasaporte', label: 'Pasaporte', Icon: IdentificationCard },
];

export function TabBar() {
  const path = usePathname();
  return (
    <nav className="oq-tabs" aria-label="Secciones">
      {TABS.map(({ href, label, Icon }) => {
        const active = href === '/' ? path === '/' : path.startsWith(href);
        return (
          <Link key={href} href={href} className="oq-tab" aria-current={active ? 'page' : undefined}>
            <Icon weight={active ? 'fill' : 'bold'} size={26} />
            {label}
          </Link>
        );
      })}
    </nav>
  );
}
