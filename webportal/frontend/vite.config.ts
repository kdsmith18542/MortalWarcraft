import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'

// The Atlas is served under /atlas/ in production (nginx), so built asset URLs
// must carry that prefix. Dev keeps the root base for the local proxy.
export default defineConfig(({ mode }) => ({
  base: mode === 'production' ? '/atlas/' : '/',
  plugins: [react()],
  server: {
    port: 3000,
    proxy: {
      '/api': {
        target: 'http://localhost:8080',
        changeOrigin: true,
      },
    },
  },
}))
