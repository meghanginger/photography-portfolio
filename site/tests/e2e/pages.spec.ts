import { readdirSync } from 'node:fs';
import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

// Every page in the build is tested, so new pages are covered automatically.
const pages = readdirSync('dist', { recursive: true, encoding: 'utf8' })
  .filter((file) => file.endsWith('.html') && file !== '404.html')
  .map((file) => `/${file.replace(/\.html$/, '').replace(/(^|\/)index$/, '')}`);

for (const path of pages) {
  test(`${path} renders cleanly`, async ({ page }, info) => {
    const problems: string[] = [];
    page.on('console', (m) => m.type() === 'error' && problems.push(m.text()));
    page.on('pageerror', (e) => problems.push(e.message));
    page.on('response', (r) => r.status() >= 400 && problems.push(`${r.status()} ${r.url()}`));

    await page.goto(path);
    await expect(page.locator('h1')).toHaveCount(1);

    // Lazy photos only load when scrolled to.
    for (const image of await page.locator('img').all()) {
      await image.scrollIntoViewIfNeeded();
      await expect.poll(() => image.evaluate((i: HTMLImageElement) => i.complete && i.naturalWidth > 0), { message: 'photo loads' }).toBe(true);
      // Never cropped: the shape on screen matches the shape in the manifest.
      const stretch = await image.evaluate((i: HTMLImageElement) => {
        const box = i.getBoundingClientRect();
        return box.width / box.height / (Number(i.getAttribute('width')) / Number(i.getAttribute('height')));
      });
      expect(Math.abs(stretch - 1)).toBeLessThan(0.02);
    }

    // Everything in an essay shares one centre line.
    const offCentre = await page.locator('.essay > *').evaluateAll((items) =>
      items
        .map((item) => item.getBoundingClientRect())
        .map((box) => Math.abs(box.left + box.width / 2 - document.documentElement.clientWidth / 2))
        .filter((distance) => distance > 1),
    );
    expect(offCentre, 'items off centre').toEqual([]);

    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(sideways, 'sideways scrolling').toBeLessThanOrEqual(0);

    const { violations } = await new AxeBuilder({ page }).analyze();
    const serious = violations.filter((v) => v.impact === 'serious' || v.impact === 'critical');
    expect(serious.map((v) => `${v.id}: ${v.help}`)).toEqual([]);
    expect(problems).toEqual([]);

    await page.evaluate(() => window.scrollTo(0, 0));
    await page.screenshot({ path: `test-results/screenshots/${info.project.name}${path === '/' ? '/home' : path}.png`, fullPage: true });
  });
}

test('an unknown address shows the 404 page', async ({ page }) => {
  const response = await page.goto('/nothing-here');
  expect(response?.status()).toBe(404);
  await expect(page.locator('h1')).toHaveText('Page not found');
});
