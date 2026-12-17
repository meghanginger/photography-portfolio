import { defineConfig } from '@playwright/test';

const port = 4399;
const sizes = { phone: [390, 844], tablet: [768, 1024], desktop: [1440, 900] } as const;

export default defineConfig({
  testDir: 'tests/e2e',
  outputDir: 'test-results',
  forbidOnly: !!process.env.CI,
  reporter: 'line',
  use: { baseURL: `http://localhost:${port}` },
  projects: Object.entries(sizes).map(([name, [width, height]]) => ({
    name,
    use: { browserName: 'chromium' as const, viewport: { width, height } },
  })),
  webServer: {
    command: `npx astro preview --ignore-lock --port ${port}`,
    port,
    reuseExistingServer: false,
  },
});
