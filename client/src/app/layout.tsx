// src/app/layout.tsx
import '../styles/globals.css';
import type { ReactNode } from 'react';
import ThemeProvider from '../components/ThemeProvider';

export const metadata = {
  title: 'RTC Project',
  description: 'Real-Time Chat Project',
};

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="fr" suppressHydrationWarning>
      <body className="bg-background text-foreground dark:bg-[#1a1a1a] dark:text-white">
        <ThemeProvider>
          <main className="h-screen grid grid-cols-[4rem_16rem_1fr]">
            {children}
          </main>
        </ThemeProvider>
      </body>
    </html>
  );
}
