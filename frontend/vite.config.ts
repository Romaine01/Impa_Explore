import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import { VitePWA } from 'vite-plugin-pwa'

declare const process: { env: Record<string, string | undefined> }

export default defineConfig({
  server: { proxy: { '/api': process.env.IMPAEXPLORE_API_PROXY_TARGET || 'http://127.0.0.1:8000' } },
  optimizeDeps: { exclude: ['virtual:pwa-register'] },
  plugins: [
    react(),
    VitePWA({
      registerType: 'autoUpdate',
      includeAssets: ['icon.svg'],
      manifest: {
        name: 'ImpaExplore',
        short_name: 'ImpaExplore',
        description: 'Discover local experiences and independent guides in Impasug-ong, Bukidnon.',
        theme_color: '#1B5E20',
        background_color: '#FAFAF8',
        display: 'standalone',
        start_url: '/',
        icons: [{ src: '/icon.svg', sizes: 'any', type: 'image/svg+xml', purpose: 'any maskable' }],
      },
      workbox: {
        navigateFallback: '/index.html',
        navigateFallbackDenylist: [/^\/api\//, /^\/webhooks\//, /^\/reset-password\//],
        globPatterns: ['**/*.{js,css,html,svg}'],
        runtimeCaching: [],
      },
    }),
  ],
})
