/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      colors: {
        mortal: {
          darker: '#07070c',
          dark: '#101018',
          panel: '#15151f',
          card: '#1a1a26',
          line: '#262636',
          accent: '#8b4513',
          ember: '#c2410c',
          blood: '#dc2626',
          gold: '#e8b64c',
          goldbright: '#ffd700',
          golddeep: '#9a6b1f',
          parchment: '#e8dcc0',
          muted: '#9ca3af',
          faint: '#6b7280',
        },
        faction: {
          horde: '#ef4444',
          alliance: '#3b82f6',
          independent: '#9ca3af',
        },
      },
      fontFamily: {
        display: ['Cinzel', '"Times New Roman"', 'serif'],
        body: ['Inter', 'system-ui', 'sans-serif'],
      },
      boxShadow: {
        'gold': '0 0 0 1px rgba(232,182,76,0.35), 0 8px 30px -8px rgba(232,182,76,0.25)',
        'card': '0 10px 40px -12px rgba(0,0,0,0.8)',
        'glow-red': '0 0 24px -6px rgba(239,68,68,0.6)',
        'glow-gold': '0 0 24px -6px rgba(232,182,76,0.5)',
      },
      backgroundImage: {
        'hero-radial': 'radial-gradient(ellipse 80% 60% at 50% 0%, rgba(232,182,76,0.14), transparent 70%)',
        'gold-gradient': 'linear-gradient(135deg, #ffd700 0%, #e8b64c 40%, #9a6b1f 100%)',
        'ember-gradient': 'linear-gradient(135deg, #ef4444 0%, #c2410c 100%)',
        'panel-gradient': 'linear-gradient(180deg, rgba(26,26,38,0.95) 0%, rgba(16,16,24,0.98) 100%)',
      },
      animation: {
        'pulse-slow': 'pulse 3s cubic-bezier(0.4, 0, 0.6, 1) infinite',
        'shimmer': 'shimmer 1.6s linear infinite',
        'fade-up': 'fadeUp 0.5s ease-out both',
      },
      keyframes: {
        shimmer: {
          '0%': { backgroundPosition: '-400px 0' },
          '100%': { backgroundPosition: '400px 0' },
        },
        fadeUp: {
          '0%': { opacity: '0', transform: 'translateY(10px)' },
          '100%': { opacity: '1', transform: 'translateY(0)' },
        },
      },
    },
  },
  plugins: [],
}
