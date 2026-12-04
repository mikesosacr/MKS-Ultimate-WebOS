/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./browser.html",
    "./terminal.html",
    "./ssh-manager.html",
    "./tool-scanner.html",
    "./installer.html",
    "./src/**/*.{js,ts,jsx,tsx}",
  ],
  darkMode: 'class',
  theme: {
    extend: {
      fontFamily: {
        sans: ['Inter', 'system-ui', '-apple-system', 'sans-serif'],
        mono: ['JetBrains Mono', 'monospace'],
      },
      borderRadius: {
        'mks': '14px',
        'mks-sm': '10px',
        'mks-lg': '18px',
        'mks-xl': '24px',
      },
      colors: {
        mks: {
          bg: '#071124',
          surface: '#0f172a',
          surfaceHover: '#1e293b',
          border: '#1e293b',
          accent: '#0078d4',
          accentSoft: 'rgba(0, 120, 212, 0.22)',
          accentGlow: 'rgba(56, 189, 248, 0.55)',
          text: '#f1f5f9',
          textMuted: '#94a3b8',
        },
      },
      boxShadow: {
        'win': '0 22px 55px rgba(2, 12, 36, 0.34), 0 0 0 1px rgba(255, 255, 255, 0.08) inset',
        'win-active': '0 28px 70px rgba(2, 12, 36, 0.48), 0 0 0 1.5px rgba(56, 189, 248, 0.55), 0 0 0 1px rgba(255, 255, 255, 0.12) inset',
        'dock': '0 14px 36px rgba(0, 0, 0, 0.36), 0 1px 0 rgba(255, 255, 255, 0.08) inset',
        'popover': '0 16px 40px rgba(0, 0, 0, 0.38)',
        'tooltip': '0 8px 24px rgba(0, 0, 0, 0.32)',
      },
      backdropBlur: {
        'mks': '24px',
        'mks-lg': '28px',
      },
      animation: {
        'float-wave': 'floatWave 16s ease-in-out infinite alternate',
        'slide-up': 'slideUp 0.16s ease-out',
        'slide-down': 'slideDown 0.16s ease-in',
        'fade-in': 'fadeIn 0.16s ease-out',
        'scale-in': 'scaleIn 0.14s cubic-bezier(0.22, 1, 0.36, 1)',
        'pulse-glow': 'pulseGlow 2s ease-in-out infinite',
      },
      keyframes: {
        floatWave: {
          '0%': { transform: 'translateY(0px) scale(1) rotate(-10deg)' },
          '100%': { transform: 'translateY(-22px) scale(1.06) rotate(-6deg)' },
        },
        slideUp: {
          '0%': { transform: 'translateY(10px)', opacity: '0' },
          '100%': { transform: 'translateY(0)', opacity: '1' },
        },
        slideDown: {
          '0%': { transform: 'translateY(0)', opacity: '1' },
          '100%': { transform: 'translateY(10px)', opacity: '0' },
        },
        fadeIn: {
          '0%': { opacity: '0' },
          '100%': { opacity: '1' },
        },
        scaleIn: {
          '0%': { transform: 'scale(0.95)', opacity: '0' },
          '100%': { transform: 'scale(1)', opacity: '1' },
        },
        pulseGlow: {
          '0%, 100%': { boxShadow: '0 0 18px rgba(56, 189, 248, 0.55)' },
          '50%': { boxShadow: '0 0 32px rgba(56, 189, 248, 0.85)' },
        },
      },
    },
  },
  plugins: [],
}