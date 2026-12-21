import { readdirSync, readFileSync } from 'node:fs';
import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';
import { servePhotos } from './photos.ts';

test.beforeEach(({ page }) => servePhotos(page));

// Every page in the build is tested, so new pages are covered automatically.
const pages = readdirSync('dist', { recursive: true, encoding: 'utf8' })
  .filter((file) => file.endsWith('.html') && file !== '404.html')
  .map((file) => `/${file.replace(/\.html$/, '').replace(/(^|\/)index$/, '')}`);

// The published essays, whatever they are, so these tests follow the content.
const essays = pages.filter((path) => path.startsWith('/posts/'));

for (const path of pages) {
  test(`${path} renders cleanly`, async ({ page }, info) => {
    const problems: string[] = [];
    page.on('console', (m) => m.type() === 'error' && problems.push(m.text()));
    page.on('pageerror', (e) => problems.push(e.message));
    page.on('response', (r) => r.status() >= 400 && problems.push(`${r.status()} ${r.url()}`));
    // Pages must work from this build alone, so nothing may come from elsewhere,
    // such as photos on R2. Build with the default IMAGE_BASE to test.
    await page.route(
      (url) => url.origin !== new URL(info.project.use.baseURL!).origin,
      (route) => {
        problems.push(`request outside the site: ${route.request().url()}`);
        return route.abort();
      },
    );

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

    // Everything in an essay, and the portfolio mosaic as a whole, shares one centre line.
    const offCentre = await page.locator('.essay > *, main > .portfolio').evaluateAll((items) =>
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

test('the menu links to every section and marks the current one', async ({ page }) => {
  // Collections is in the menu only when at least one is published.
  const hasCollections = essays.length > 0;
  const labels = hasCollections ? ['Portfolio', 'Collections', 'About'] : ['Portfolio', 'About'];
  const sections = [['/', 'Portfolio'], ...(hasCollections ? [['/collections', 'Collections']] : []), ...essays.map((path) => [path, 'Collections']), ['/about', 'About']];
  for (const [path, current] of sections) {
    await page.goto(path!);
    const menu = page.getByRole('navigation', { name: 'Main' });
    await expect(menu.getByRole('link')).toHaveText(labels);
    await expect(menu.locator('[aria-current="page"]')).toHaveText(current!);
  }
  if (hasCollections) {
    await page.getByRole('navigation', { name: 'Main' }).getByRole('link', { name: 'Collections' }).click();
    await expect(page).toHaveURL(/\/collections$/);
  }
  await page.getByRole('navigation', { name: 'Main' }).getByRole('link', { name: 'Portfolio' }).click();
  await expect(page).toHaveURL(/:\d+\/$/);
  await expect(page.locator('.portfolio')).toBeVisible();
});

test('the old /portfolio address redirects to the home page', () => {
  // Cloudflare applies _redirects; the local preview server does not, so check the rule itself.
  const rules = readFileSync('dist/_redirects', 'utf8').split('\n').filter((line) => line && !line.startsWith('#'));
  expect(rules).toContain('/portfolio / 301');
});

test('the feed is served as RSS and links to every published essay', async ({ request }) => {
  const response = await request.get('/rss.xml');
  expect(response.status()).toBe(200);
  expect(response.headers()['content-type']).toMatch(/xml/);
  const feed = await response.text();
  expect(feed).toContain('<rss version="2.0">');
  for (const path of essays) expect(feed).toContain(`<link>https://meghanavery.com${path}</link>`);
  expect(feed.match(/<item>/g) ?? []).toHaveLength(essays.length);
});

test('an unknown address shows the 404 page', async ({ page }) => {
  const response = await page.goto('/nothing-here');
  expect(response?.status()).toBe(404);
  await expect(page.locator('h1')).toHaveText('Page not found');
});

test('Cutive Mono loads from this site for everything but running text', async ({ page }) => {
  const fonts: string[] = [];
  page.on('response', (r) => r.url().includes('/fonts/') && fonts.push(`${r.status()} ${new URL(r.url()).pathname}`));
  for (const path of ['/', '/collections', ...essays, '/about']) {
    await page.goto(path);
    await page.evaluate(() => document.fonts.ready);
    expect(await page.evaluate(() => document.fonts.check('16px "Cutive Mono"')), 'font loaded').toBe(true);
    const family = (selector: string) => page.locator(selector).first().evaluate((e) => getComputedStyle(e).fontFamily);
    for (const selector of ['.name', '.menu a', 'h1:not(.visually-hidden), h2']) {
      if ((await page.locator(selector).count()) > 0) expect(await family(selector), selector).toMatch(/^"?Cutive Mono/);
    }
    // Running text keeps the serif.
    for (const selector of ['.essay p:not(.date)', '.entry p:not(.date)']) {
      if ((await page.locator(selector).count()) > 0) expect(await family(selector), selector).not.toMatch(/Cutive Mono/);
    }
  }
  expect(fonts).toContain('200 /fonts/cutive-mono-v23-latin.woff2');
});
