// app/vite.config.ts
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

export default defineConfig({
  // Tells Vite to look inside the current directory (`app/`)
  root: '.',
  // Specifies the output directory for the build (e.g., app/dist)
  build: {
    outDir: 'dist',
  },
});