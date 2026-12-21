/** Runs the real build on small broken content. Each must fail and name the file. */
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, expect, test } from 'vitest';

const folders: string[] = [];
afterEach(() => folders.splice(0).forEach((f) => rmSync(f, { recursive: true, force: true })));

const photo = { hash: 'abcd1234', width: 1600, height: 1067, colour: '#888888', sizes: [480, 800, 1200, 1600] };
const good = { title: 'Test', date: '2027-01-10', summary: 'A summary.', cover: '01.jpg', draft: 'false' };

const goodPortfolio = '- file: 01.jpg\n  alt: A hill\n  caption: First\n- file: 02.jpg\n  alt: A field\n';

function build(body: string, fields: Partial<typeof good> = good, portfolio = goodPortfolio, about = 'Text.') {
  const root = mkdtempSync(join(tmpdir(), 'site-test-'));
  folders.push(root);
  const post = join(root, 'content/posts/test-essay');
  mkdirSync(post, { recursive: true });
  const frontmatter = Object.entries(fields).map(([k, v]) => `${k}: ${v}`).join('\n');
  writeFileSync(join(post, 'index.md'), `---\n${frontmatter}\n---\n\n${body}\n`);
  mkdirSync(join(root, 'content/portfolio'));
  writeFileSync(join(root, 'content/portfolio/portfolio.yaml'), portfolio);
  mkdirSync(join(root, 'content/about'));
  writeFileSync(join(root, 'content/about/index.md'), `---\ntitle: About\ndescription: About.\n---\n\n${about}\n`);
  const photos = Object.fromEntries(
    ['01', '02', '03'].flatMap((n) => [`posts/test-essay/${n}.jpg`, `portfolio/${n}.jpg`, `about/${n}.jpg`]).map((key) => [key, photo]),
  );
  writeFileSync(join(root, 'content/manifest.json'), JSON.stringify({ version: 1, photos }));

  const env = { ...process.env, CONTENT_DIR: join(root, 'content'), OUT_DIR: join(root, 'dist'), CACHE_DIR: join(root, 'cache'), NODE_ENV: 'production', NO_COLOR: '1' };
  const run = spawnSync('npx', ['astro', 'build', '--force'], { env, encoding: 'utf8' });
  const read = (file: string) => (existsSync(join(root, 'dist', file)) ? readFileSync(join(root, 'dist', file), 'utf8') : '');
  return {
    ok: run.status === 0,
    output: run.stdout + run.stderr,
    html: read('posts/test-essay.html'),
    portfolio: read('index.html'), // the portfolio is the home page
    about: read('about.html'),
    collections: read('collections.html'),
    feed: read('rss.xml'),
  };
}

test('a correct essay builds', () => {
  const { ok, output, html } = build('Meet at 5:30 today.\n\n![A hill](01.jpg "Caption")');
  expect(ok, output).toBe(true);
  expect(html).toContain('alt="A hill"');
  expect(html).toContain('<figcaption>Caption</figcaption>');
  expect(html).toContain('Meet at 5:30 today.');
});

test.each(['title', 'date', 'summary', 'cover', 'draft'] as const)('missing %s fails', (field) => {
  const { [field]: _removed, ...rest } = good;
  const { ok, output } = build('Text.', rest);
  expect(ok).toBe(false);
  expect(output).toContain('test-essay');
  expect(output).toContain(field);
});

test('a photo missing from the manifest fails', () => {
  const { ok, output } = build('![A hill](99.jpg)');
  expect(ok).toBe(false);
  expect(output).toContain('content/posts/test-essay/index.md');
  expect(output).toContain('99.jpg');
});

test('a cover missing from the manifest fails', () => {
  const { ok, output } = build('Text.', { ...good, cover: '99.jpg' });
  expect(ok).toBe(false);
  expect(output).toContain('content/posts/test-essay/index.md');
});

test('empty alt text fails', () => {
  const { ok, output } = build('![](01.jpg)');
  expect(ok).toBe(false);
  expect(output).toContain('content/posts/test-essay/index.md');
  expect(output).toContain('alt text');
});

test('a pair with one photo fails', () => {
  const { ok, output } = build(':::pair\n![A hill](01.jpg)\n:::');
  expect(ok).toBe(false);
  expect(output).toContain('exactly two photos');
});

test('a draft is left out of a production build and its feed', () => {
  const { ok, output, html, feed } = build('Text.', { ...good, draft: 'true' });
  expect(ok, output).toBe(true);
  expect(html).toBe('');
  expect(feed).toContain('<rss');
  expect(feed).not.toContain('test-essay');
});

test('a draft is left out of the feed even when drafts are shown', () => {
  process.env.SHOW_DRAFTS = '1';
  try {
    const { ok, output, html, feed } = build('Text.', { ...good, draft: 'true' });
    expect(ok, output).toBe(true);
    expect(html).toContain('Text.');
    expect(feed).not.toContain('test-essay');
  } finally {
    delete process.env.SHOW_DRAFTS;
  }
});

test('the feed lists published essays', () => {
  const { ok, output, feed } = build('Text.');
  expect(ok, output).toBe(true);
  expect(feed).toContain('<link>https://meghanavery.com/posts/test-essay</link>');
  expect(feed).toContain('<description>A summary.</description>');
});

test('the portfolio keeps its order, alt text and captions', () => {
  const { ok, output, portfolio } = build('Text.', good, '- file: 02.jpg\n  alt: A field\n- file: 01.jpg\n  alt: A hill\n  caption: Last\n');
  expect(ok, output).toBe(true);
  expect(portfolio.indexOf('alt="A field"')).toBeGreaterThan(-1);
  expect(portfolio.indexOf('alt="A field"')).toBeLessThan(portfolio.indexOf('alt="A hill"'));
  // Captions go to the full-screen viewer (in its data, escaped), not under the photos.
  expect(portfolio).not.toContain('<figcaption');
  expect(portfolio).toContain('&quot;caption&quot;:[0,&quot;Last&quot;]');
});

test('a portfolio photo missing from the manifest fails', () => {
  const { ok, output } = build('Text.', good, '- file: 01.jpg\n  alt: A hill\n- file: 99.jpg\n  alt: A lake\n');
  expect(ok).toBe(false);
  expect(output).toContain('content/portfolio/portfolio.yaml');
  expect(output).toContain('99.jpg');
});

test.each([
  ['empty', '- file: 02.jpg\n  alt: ""\n'],
  ['blank', '- file: 02.jpg\n  alt: "  "\n'],
  ['missing', '- file: 02.jpg\n  caption: No alt\n'],
])('%s portfolio alt text fails', (_kind, portfolio) => {
  const { ok, output } = build('Text.', good, portfolio);
  expect(ok).toBe(false);
  expect(output).toContain('content/portfolio/portfolio.yaml');
  expect(output).toContain('02.jpg');
  expect(output).toContain('alt text');
});

test('a misspelt portfolio field fails', () => {
  const { ok, output } = build('Text.', good, '- file: 01.jpg\n  alt: A hill\n  captoin: Typo\n');
  expect(ok).toBe(false);
  expect(output).toContain('content/portfolio/portfolio.yaml');
  expect(output).toContain('captoin');
});

test('the about page can show photos in every layout', () => {
  const { ok, output, about } = build('Text.', good, goodPortfolio, 'Hello.\n\n![Me at work](01.jpg "Caption")\n\n:::pair\n![A](02.jpg)\n![B](03.jpg)\n:::');
  expect(ok, output).toBe(true);
  expect(about).toContain('alt="Me at work"');
  expect(about).toContain('<figcaption>Caption</figcaption>');
  expect(about).toContain('class="photos pair"');
});

test('an about photo missing from the manifest fails', () => {
  const { ok, output } = build('Text.', good, goodPortfolio, '![Me at work](99.jpg)');
  expect(ok).toBe(false);
  expect(output).toContain('content/about/index.md');
  expect(output).toContain('about/99.jpg');
});

test('the Collections tab appears only once a collection is published', () => {
  const published = build('Text.');
  expect(published.ok, published.output).toBe(true);
  expect(published.portfolio).toContain('href="/collections"');
  expect(published.collections).not.toContain('Collections are on the way.');

  const draftOnly = build('Text.', { ...good, draft: 'true' });
  expect(draftOnly.ok, draftOnly.output).toBe(true);
  for (const page of [draftOnly.portfolio, draftOnly.about, draftOnly.collections]) {
    expect(page).not.toContain('href="/collections"');
  }
  // Anyone who still goes to the address finds a sentence, not a blank page.
  expect(draftOnly.collections).toContain('Collections are on the way.');
});
