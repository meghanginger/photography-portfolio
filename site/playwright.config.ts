import { createHash } from 'node:crypto';
import { defineConfig } from '@playwright/test';

// Each copy of the repo gets its own port, so checks in parallel worktrees
// do not collide.
const port = Number(process.env.PREVIEW_PORT) || 4300 + (createHash('sha256').update(process.cwd()).digest()[0]! % 200);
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
