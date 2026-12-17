/**
 * Makes the stand-in photos for milestone 1, and the manifest that describes
 * them. `studio build` replaces this in milestone 2, so delete it then.
 */
import { createHash } from 'node:crypto';
import { mkdir, rm, writeFile } from 'node:fs/promises';
import sharp from 'sharp';

const SIZES = [480, 800, 1200, 1600];
const gradient = (from: string, to: string) =>
  `<defs><linearGradient id="g" x2="0" y2="1"><stop stop-color="${from}"/><stop offset="1" stop-color="${to}"/></linearGradient></defs><rect width="100%" height="100%" fill="url(#g)"/>`;

const photos = [
  { file: '01.jpg', width: 1600, height: 1067, colour: '#9d9d9b', art: `${gradient('#d9d9d6', '#a9a9a6')}<rect y="760" width="1600" height="307" fill="#3a3a39"/>` },
  { file: '02.jpg', width: 1600, height: 1067, colour: '#7d7d7b', art: `${gradient('#8f8f8c', '#b9b9b5')}<circle cx="1080" cy="600" r="150" fill="#ecece8"/><rect y="820" width="1600" height="247" fill="#2c2c2b"/>` },
  { file: '03.jpg', width: 1067, height: 1600, colour: '#6b6b69', art: `${gradient('#5c5c5a', '#3d3d3c')}<rect x="380" width="300" height="1600" fill="#c9c9c5"/>` },
  { file: '04.jpg', width: 1067, height: 1600, colour: '#b4b4b1', art: `${gradient('#dcdcd8', '#b1b1ad')}<rect x="300" width="300" height="1600" fill="#4a4a48"/>` },
];

const output = 'public/img';
await rm(output, { recursive: true, force: true });
const manifest = { version: 1, photos: {} as Record<string, object> };

for (const { file, width, height, colour, art } of photos) {
  const svg = Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}">${art}</svg>`);
  const hash = createHash('sha256').update(svg).digest('hex').slice(0, 8);
  await mkdir(`${output}/${hash}`, { recursive: true });
  for (const size of SIZES) {
    const resized = sharp(svg).resize({ width: size, height: size, fit: 'inside' });
    await resized.clone().avif({ quality: 60 }).toFile(`${output}/${hash}/${size}.avif`);
    await resized.clone().jpeg({ quality: 80 }).toFile(`${output}/${hash}/${size}.jpg`);
  }
  manifest.photos[`posts/placeholder-essay/${file}`] = { hash, width, height, colour, sizes: SIZES };
}
await writeFile('../content/manifest.json', `${JSON.stringify(manifest, null, 2)}\n`);
console.log(`Made ${photos.length} placeholder photos.`);
