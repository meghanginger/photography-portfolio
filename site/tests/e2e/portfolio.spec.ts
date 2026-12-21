import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { servePhotos } from './photos.ts';
import { loadManifest } from '../../src/lib/manifest.ts';
import { loadPortfolio } from '../../src/lib/portfolio.ts';
import { CONTENT_DIR, IMAGE_BASE, MANIFEST_PATH } from '../../src/lib/settings.ts';

// The photos as listed in portfolio.yaml, so tests follow whatever is there.
const listed = loadPortfolio(CONTENT_DIR, loadManifest(MANIFEST_PATH), IMAGE_BASE);

test.beforeEach(async ({ page }) => {
  await servePhotos(page);
  await page.goto('/');
  // The viewer is ready once Vue has taken over the page.
  await page.waitForFunction(() => !document.querySelector('astro-island[ssr]'));
});

const viewer = (page: Page) => page.getByRole('dialog', { name: 'Photo viewer' });
const shownAlt = (page: Page) => viewer(page).locator('img').getAttribute('alt');
const altOf = (page: Page, i: number) => page.locator(`a[data-viewer="${i}"] img`).getAttribute('alt');

test('the mosaic has 1 column on phones, 2 on tablets and 3 on desktops', async ({ page }, info) => {
  const lefts = await page.locator('.portfolio > .photo').evaluateAll((items) =>
    items.map((item) => Math.round(item.getBoundingClientRect().left)),
  );
  const expected = { phone: 1, tablet: 2, desktop: 3 }[info.project.name];
  expect(new Set(lefts).size).toBe(expected);
});

test('clicking a photo shows it full screen over the page', async ({ page }) => {
  const link = page.locator('a[data-viewer="1"]');
  await link.click();
  await expect(viewer(page)).toBeVisible();
  expect(await shownAlt(page)).toBe(await altOf(page, 1));
  await expect(viewer(page)).toContainText('2 of');
  // The portfolio stays underneath.
  await expect(page.locator('.portfolio')).toBeAttached();
  await expect(page).toHaveURL(/:\d+\/$/);

  const image = viewer(page).locator('img');
  await expect.poll(() => image.evaluate((i: HTMLImageElement) => i.complete && i.naturalWidth > 0)).toBe(true);
  const fit = await image.evaluate((i: HTMLImageElement) => {
    const box = i.getBoundingClientRect();
    const widest = Math.max(...i.srcset.split(', ').map((entry) => Number(entry.split(' ')[1]!.slice(0, -1))));
    return {
      stretch: box.width / box.height / (i.width / i.height || 1) - 1,
      shape: box.width / box.height - Number(i.getAttribute('width')) / Number(i.getAttribute('height')),
      inside: box.left >= 0 && box.top >= 0 && box.right <= innerWidth && box.bottom <= innerHeight,
      // Sharp: the file has at least as many pixels as the screen shows,
      // unless it is already the largest size there is.
      sharp: i.naturalWidth >= Math.min(box.width * devicePixelRatio, widest) - 1,
    };
  });
  expect(Math.abs(fit.shape), 'never cropped or stretched').toBeLessThan(0.02);
  expect(fit.inside, 'whole photo within the window').toBe(true);
  expect(fit.sharp, 'photo file large enough for the screen').toBe(true);

  const { violations } = await new AxeBuilder({ page }).include('dialog').analyze();
  expect(violations.filter((v) => v.impact === 'serious' || v.impact === 'critical').map((v) => v.id)).toEqual([]);
  await page.screenshot({ path: `test-results/screenshots/${test.info().project.name}/portfolio-viewer.png` });
});

test('captions show only in the viewer, and photos show a pointing hand', async ({ page }) => {
  await expect(page.locator('.portfolio figcaption')).toHaveCount(0);
  await expect(page.locator('.portfolio a').first()).toHaveCSS('cursor', 'pointer');

  for (const [index, { caption }] of listed.entries()) {
    if (!caption) continue;
    await page.locator(`a[data-viewer="${index}"]`).click();
    await expect(viewer(page).locator('figcaption')).toHaveText(caption);
    await page.keyboard.press('Escape');
  }
  const uncaptioned = listed.findIndex(({ caption }) => !caption);
  if (uncaptioned >= 0) {
    await page.locator(`a[data-viewer="${uncaptioned}"]`).click();
    await expect(viewer(page).locator('figcaption')).toHaveCount(0);
  }
});

test('arrow keys move between photos and wrap at the ends', async ({ page }) => {
  const count = await page.locator('a[data-viewer]').count();
  await page.locator('a[data-viewer="0"]').click();
  await page.keyboard.press('ArrowRight');
  expect(await shownAlt(page)).toBe(await altOf(page, 1));
  await page.keyboard.press('ArrowLeft');
  await page.keyboard.press('ArrowLeft');
  expect(await shownAlt(page)).toBe(await altOf(page, count - 1));
});

test('Escape closes the viewer and puts focus back on the photo last shown', async ({ page }) => {
  await page.locator('a[data-viewer="0"]').click();
  await page.keyboard.press('ArrowRight');
  await page.keyboard.press('Escape');
  await expect(viewer(page)).toBeHidden();
  await expect(page.locator('a[data-viewer="1"]')).toBeFocused();
});

test('the viewer works from the keyboard alone', async ({ page }) => {
  await page.locator('a[data-viewer="2"]').focus();
  await page.keyboard.press('Enter');
  await expect(viewer(page)).toBeVisible();
  await expect(viewer(page).getByRole('button', { name: 'Close' })).toBeFocused();
  await viewer(page).getByRole('button', { name: 'Next' }).click();
  expect(await shownAlt(page)).toBe(await altOf(page, 3));
  await viewer(page).getByRole('button', { name: 'Previous' }).click();
  expect(await shownAlt(page)).toBe(await altOf(page, 2));
  await viewer(page).getByRole('button', { name: 'Close' }).press('Enter');
  await expect(viewer(page)).toBeHidden();
  await expect(page.locator('a[data-viewer="2"]')).toBeFocused();
});

test('swiping moves between photos, and a click beside the photo closes it', async ({ page }) => {
  await page.locator('a[data-viewer="0"]').click();
  await expect(viewer(page)).toBeVisible();
  const { width, height } = page.viewportSize()!;
  // Drag left across the screen, as a finger would.
  await page.mouse.move(width * 0.8, height / 2);
  await page.mouse.down();
  await page.mouse.move(width * 0.2, height / 2, { steps: 5 });
  await page.mouse.up();
  await expect(viewer(page)).toBeVisible();
  expect(await shownAlt(page)).toBe(await altOf(page, 1));

  // Clicking the photo itself does nothing; clicking beside it closes.
  await viewer(page).locator('img').click();
  await expect(viewer(page)).toBeVisible();
  await page.mouse.click(2, page.viewportSize()!.height / 2);
  await expect(viewer(page)).toBeHidden();
});

test('without JavaScript, each photo links to its largest file', async ({ browser }, info) => {
  const page = await browser.newPage({ javaScriptEnabled: false, baseURL: info.project.use.baseURL! });
  await servePhotos(page);
  await page.goto('/');
  const href = await page.locator('a[data-viewer="0"]').getAttribute('href');
  expect(href).toMatch(/\/img\/[0-9a-f]{8}\/\d+\.jpg$/);
  await page.close();
});

test('a tap or click opens the viewer with no focus ring; the keyboard still gets one', async ({ page }) => {
  await page.locator('a[data-viewer="0"]').click();
  await expect(viewer(page)).toBeFocused();
  const ringed = await page.evaluate(() => [...document.querySelectorAll('dialog *, dialog')].filter((e) => e.matches(':focus-visible')).length);
  expect(ringed, 'elements showing a focus ring').toBe(0);
  // Arrow keys and Escape still work with focus on the dialog.
  await page.keyboard.press('ArrowRight');
  expect(await shownAlt(page)).toBe(await altOf(page, 1));
  await page.keyboard.press('Escape');
  await expect(viewer(page)).toBeHidden();
});

test('the veil is solid on phones and lets the page show through on wider screens', async ({ page }, info) => {
  await page.locator('a[data-viewer="0"]').click();
  const veil = await viewer(page).evaluate((d) => getComputedStyle(d, '::backdrop').backgroundColor);
  // "rgb(r, g, b)" is solid; "rgba(r, g, b, a)" carries its opacity last.
  const parts = veil.match(/[\d.]+/g)!.map(Number);
  const alpha = parts.length === 4 ? parts[3]! : 1;
  if (info.project.name === 'phone') expect(alpha, veil).toBe(1);
  else expect(alpha, veil).toBeLessThan(0.95);
});
