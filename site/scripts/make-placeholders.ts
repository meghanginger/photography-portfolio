/**
 * Makes the stand-in photos and the manifest that describes them, in the same
 * format as `studio build` (see "Manifest" in SPEC.md). Delete this script
 * once studio is merged and builds the real photos.
 */
import { createHash } from 'node:crypto';
import { mkdir, rm, writeFile } from 'node:fs/promises';
import sharp from 'sharp';

const SIZES = [480, 800, 1200, 1600];
const gradient = (from: string, to: string) =>
  `<defs><linearGradient id="g" x2="0" y2="1"><stop stop-color="${from}"/><stop offset="1" stop-color="${to}"/></linearGradient></defs><rect width="100%" height="100%" fill="url(#g)"/>`;

interface Placeholder {
  key: string;
  width: number;
  height: number;
  colour: string;
  art: string;
}

const essay: Placeholder[] = [
  { key: 'posts/placeholder-essay/01.jpg', width: 1600, height: 1067, colour: '#9d9d9b', art: `${gradient('#d9d9d6', '#a9a9a6')}<rect y="760" width="1600" height="307" fill="#3a3a39"/>` },
  { key: 'posts/placeholder-essay/02.jpg', width: 1600, height: 1067, colour: '#7d7d7b', art: `${gradient('#8f8f8c', '#b9b9b5')}<circle cx="1080" cy="600" r="150" fill="#ecece8"/><rect y="820" width="1600" height="247" fill="#2c2c2b"/>` },
  { key: 'posts/placeholder-essay/03.jpg', width: 1067, height: 1600, colour: '#6b6b69', art: `${gradient('#5c5c5a', '#3d3d3c')}<rect x="380" width="300" height="1600" fill="#c9c9c5"/>` },
  { key: 'posts/placeholder-essay/04.jpg', width: 1067, height: 1600, colour: '#b4b4b1', art: `${gradient('#dcdcd8', '#b1b1ad')}<rect x="300" width="300" height="1600" fill="#4a4a48"/>` },
];

// Every shape the portfolio has to handle: landscape, portrait, square and panorama.
const shapes: [number, number][] = [
  [1600, 1067], [1067, 1600], [1600, 1600], [1600, 600],
  [1600, 1200], [1200, 1600], [1600, 900], [1280, 1600],
];
const tones = ['#e2e2df', '#b8b8b4', '#8e8e8a', '#646461', '#3e3e3c'];
const portfolio: Placeholder[] = shapes.map(([width, height], index) => {
  const light = tones[index % 3]!;
  const dark = tones[(index % 3) + 2]!;
  const band = Math.round(height * (0.55 + 0.05 * (index % 4)));
  return {
    key: `portfolio/${String(index + 1).padStart(2, '0')}.jpg`,
    width,
    height,
    colour: tones[(index % 3) + 1]!,
    art: `${gradient(light, tones[(index % 3) + 1]!)}<rect y="${band}" width="${width}" height="${height - band}" fill="${dark}"/><circle cx="${Math.round(width * (0.2 + 0.08 * index))}" cy="${Math.round(band * 0.6)}" r="${Math.round(Math.min(width, height) * 0.08)}" fill="#f4f4f1"/>`,
  };
});

const output = 'public/img';
await rm(output, { recursive: true, force: true });
const manifest = { version: 1, photos: {} as Record<string, object> };

for (const { key, width, height, colour, art } of [...essay, ...portfolio]) {
  const svg = Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}">${art}</svg>`);
  const hash = createHash('sha256').update(svg).digest('hex').slice(0, 8);
  await mkdir(`${output}/${hash}`, { recursive: true });
  for (const size of SIZES) {
    const resized = sharp(svg).resize({ width: size, height: size, fit: 'inside' });
    await resized.clone().avif({ quality: 60 }).toFile(`${output}/${hash}/${size}.avif`);
    await resized.clone().jpeg({ quality: 80 }).toFile(`${output}/${hash}/${size}.jpg`);
  }
  manifest.photos[key] = { hash, width, height, colour, sizes: SIZES };
}
await writeFile('../content/manifest.json', `${JSON.stringify(manifest, null, 2)}\n`);
console.log(`Made ${essay.length + portfolio.length} placeholder photos.`);
