import { expect, test } from 'vitest';
import { pictureData } from '../../src/lib/picture.ts';

test('portrait photos report their real widths, not their long edge', () => {
  const photo = { hash: 'abcd1234', width: 1067, height: 1600, colour: '#888888', sizes: [480, 1600] };
  const { avif, src } = pictureData(photo, 'column', '/img');
  expect(avif).toBe('/img/abcd1234/480.avif 320w, /img/abcd1234/1600.avif 1067w');
  expect(src).toBe('/img/abcd1234/1600.jpg');
});

test('the mosaic asks for column-sized photos, and the viewer for full-width ones', () => {
  const photo = { hash: 'abcd1234', width: 1600, height: 1067, colour: '#888888', sizes: [480, 1600] };
  expect(pictureData(photo, 'portfolio', '/img').sizes).toContain('(min-width: 1240px) 387px');
  expect(pictureData(photo, 'viewer', '/img').sizes).toBe('100vw');
});
