'use client';

import { PrivyProvider } from '@privy-io/react-auth';
import { AuthGate } from '@/components/AuthGate';
import { OnboardingGate } from '@/components/OnboardingGate';
import { StoreProvider } from '@/lib/store';

const APP_ID = process.env.NEXT_PUBLIC_PRIVY_APP_ID ?? '';

export function Providers({ children }: { children: React.ReactNode }) {
  return (
    <PrivyProvider
      appId={APP_ID}
      config={{
        loginMethods: ['email', 'google'],
        appearance: {
          theme: 'light',
          accentColor: '#7552cc',
          logo: '/icon.svg',
          walletChainType: 'solana-only',
          showWalletLoginFirst: false,
        },
        embeddedWallets: {
          // D30: una sola wallet por usuario, creada en el login.
          solana: { createOnLogin: 'users-without-wallets' },
          ethereum: { createOnLogin: 'off' },
          // Sin pantallas de wallet: el usuario confirma el canje en nuestra propia hoja.
          showWalletUIs: false,
        },
      }}
    >
      <AuthGate>
        <StoreProvider>
          <OnboardingGate>{children}</OnboardingGate>
        </StoreProvider>
      </AuthGate>
    </PrivyProvider>
  );
}
