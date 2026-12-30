/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{js,ts,jsx,tsx}"],
  theme: {
    extend: {
      colors: {
        graphite: {
          950: "#0b0d10",
          900: "#101318",
          850: "#151921",
          800: "#1b2029",
          700: "#262d38",
          600: "#353f4e"
        },
        accent: {
          500: "#3b82f6",
          400: "#60a5fa",
          600: "#2563eb"
        }
      },
      fontFamily: {
        mono: ["JetBrains Mono", "Fira Code", "ui-monospace", "SFMono-Regular", "monospace"],
        sans: ["Inter", "system-ui", "-apple-system", "sans-serif"]
      }
    }
  },
  plugins: []
};
