/** @type {import('tailwindcss').Config} */
export default {
  content: ['./index.html', './src/**/*.{ts,tsx}'],
  theme: {
    extend: {
      colors: {
        forest: {
          DEFAULT: '#1B5E20',
          deep: '#124116',
          soft: '#ECF5EC',
        },
        gold: {
          DEFAULT: '#CA8A04',
          soft: '#FEF7E6',
          ink: '#713F12',
        },
        paper: {
          DEFAULT: '#FAFAF8',
          subtle: '#F3F3EE',
        },
      },
      fontFamily: {
        sans: ['"Plus Jakarta Sans"', 'ui-sans-serif', 'system-ui', '-apple-system', 'BlinkMacSystemFont', '"Segoe UI"', 'sans-serif'],
        display: ['"Fraunces"', 'Georgia', 'ui-serif', 'serif'],
      },
    },
  },
  plugins: [],
}
