import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import tailwindcss from '@tailwindcss/vite';
import path from 'path';
import { fileURLToPath } from 'url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));

export default defineConfig({
  plugins: [
    svelte({
      compilerOptions: {
        runes: true
      }
    }),
    tailwindcss()
  ],
  resolve: {
    alias: {
      '': path.resolve(__dirname, 'src/lib'),
      '': path.resolve(__dirname, 'src/lib/components'),
      '': path.resolve(__dirname, 'src/lib/stores'),
      '': path.resolve(__dirname, 'src/lib/api')
    }
  },
  build: {
    target: 'es2022',
    minify: 'esbuild',
    sourcemap: true
  },
  server: {
    port: 1420,
    strictPort: true
  },
  envPrefix: ['TAURI_', 'VITE_']
});
