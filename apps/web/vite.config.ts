import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [sveltekit()],
  // Faz o Vitest usar os entry points "browser" do pacote `svelte` mesmo rodando em Node —
  // sem isso, $effect/$state dentro de testes (ex.: lib/stores/*.svelte.test.ts) resolvem
  // para a build server-side, onde efeitos não rodam. https://svelte.dev/docs/svelte/testing
  resolve: process.env.VITEST ? { conditions: ['browser'] } : undefined,
  server: {
    port: 5173,
    proxy: {
      '/api': {
        target: 'http://localhost:7420',
        changeOrigin: true,
        ws: true
      }
    }
  }
});
