import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import tailwindcss from '@tailwindcss/vite';

export default defineConfig({
  plugins: [react(), tailwindcss(), {
    name: 'demo-assets',
    configureServer(server) {
      server.middlewares.use((req, _res, next) => {
        if (req.url?.startsWith('/demo-assets/')) req.url = req.url.replace('/demo-assets/', '/scripts/demo/out/');
        next();
      });
    },
  }],
  clearScreen: false,
  server: { strictPort: true },
  build: { rollupOptions: { input: 'index.html' } },
});
