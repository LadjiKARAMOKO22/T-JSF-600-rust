// tailwind.config.js
module.exports = {
  darkMode: 'class',
  content: ['./src/**/*.{js,ts,jsx,tsx}'],
  theme: {
    extend: {
      colors: {
        background: '#ffffff',
        foreground: '#1a1a1a',
        dark: {
          background: '#1a1a1a',
          foreground: '#f5f5f5',
        },
        accent: '#e11d48',
      },
    },
  },
  plugins: [],
};
