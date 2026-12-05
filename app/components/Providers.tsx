'use client';

import { AuthGate } from '@/components/AuthGate';
import { OnboardingGate } from '@/components/OnboardingGate';
import { StoreProvider } from '@/lib/store';

export function Providers({ children }: { children: React.ReactNode }) {
  return (
    <AuthGate>
      {(onUnauthorized) => (
        <StoreProvider onUnauthorized={onUnauthorized}>
          <OnboardingGate>{children}</OnboardingGate>
        </StoreProvider>
      )}
    </AuthGate>
  );
}
