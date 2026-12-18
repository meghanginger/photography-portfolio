import { defineConfig } from 'cf/config';

export default defineConfig({
  worker: {
    name: 'photography-portfolio',
    compatibilityDate: '2026-12-17',
    assets: { htmlHandling: 'auto-trailing-slash', notFoundHandling: '404-page' },
    domains: ['meghanavery.com'],
    // Gives each branch a preview link on workers.dev.
    workersDev: true,
    previewUrls: true,
  },
});
