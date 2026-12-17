/** Runs the real build on small broken essays. Each must fail and name the file. */
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, expect, test } from 'vitest';

const folders: string[] = [];
afterEach(() => folders.splice(0).forEach((f) => rmSync(f, { recursive: true, force: true })));

const photo = { hash: 'abcd1234', width: 1600, height: 1067, colour: '#888888', sizes: [480, 800, 1200, 1600] };
const good = { title: 'Test', date: '2027-01-10', summary: 'A summary.', cover: '01.jpg', draft: 'false' };

function build(body: string, fields: Partial<typeof good> = good) {
  const root = mkdtempSync(join(tmpdir(), 'site-test-'));
  folders.push(root);
  const post = join(root, 'content/posts/test-essay');
  mkdirSync(post, { recursive: true });
  const frontmatter = Object.entries(fields).map(([k, v]) => `${k}: ${v}`).join('\n');
  writeFileSync(join(post, 'index.md'), `---\n${frontmatter}\n---\n\n${body}\n`);
  const photos = Object.fromEntries(['01', '02', '03'].map((n) => [`posts/test-essay/${n}.jpg`, photo]));
  writeFileSync(join(root, 'content/manifest.json'), JSON.stringify({ version: 1, photos }));

  const env = { ...process.env, CONTENT_DIR: join(root, 'content'), OUT_DIR: join(root, 'dist'), CACHE_DIR: join(root, 'cache'), NODE_ENV: 'production', NO_COLOR: '1' };
  const run = spawnSync('npx', ['astro', 'build', '--force'], { env, encoding: 'utf8' });
  const page = join(root, 'dist/posts/test-essay.html');
  return {
    ok: run.status === 0,
    output: run.stdout + run.stderr,
    html: existsSync(page) ? readFileSync(page, 'utf8') : '',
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

test('a draft is left out of a production build', () => {
  const { ok, output, html } = build('Text.', { ...good, draft: 'true' });
  expect(ok, output).toBe(true);
  expect(html).toBe('');
});
