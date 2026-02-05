'use client';

import { useTheme } from 'next-themes';

export default function ThemeToggle() {
  const { theme, setTheme } = useTheme();

  return (
    <button
      onClick={() => setTheme(theme === 'light' ? 'dark' : 'light')}
      className="text-2xl p-2 hover:text-rose-600"
    >
      {theme === 'light' ? '🌙' : '☀️'}
    </button>
  );
}
