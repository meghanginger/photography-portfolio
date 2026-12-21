import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import type { Page, Route } from '@playwright/test';
import sharp from 'sharp';
import { loadManifest } from '../../src/lib/manifest.ts';
import { LOCAL_IMAGES_DIR, MANIFEST_PATH } from '../../src/lib/settings.ts';

/**
 * Real photos exist only on the owner's Mac (in images/) and on R2, so on
 * GitHub the tests would see broken images. Each photo request is answered
 * with the first of: the file the site serves (the placeholders), the file
 * studio made, or a plain stand-in with the photo's exact shape and colour,
 * so layout checks still mean something.
 */
export async function servePhotos(page: Page) {
  const photos = new Map(Object.values(loadManifest(MANIFEST_PATH).photos).map((p) => [p.hash, p]));
  await page.route(/\/img\/[0-9a-f]+\/\d+\.(avif|jpg)$/, (route) =>
    answer(route).catch((error: Error) => {
      // The browser dropped the request, or the test finished, for example when
      // the photo viewer moved on before a photo arrived. Nothing is waiting for it.
      if (!/disposed|closed|test ended/i.test(error.message)) throw error;
    }),
  );

  async function answer(route: Route) {
    const served = await route.fetch();
    if (served.ok()) return route.fulfill({ response: served });

    const [, hash, size, format] = new URL(route.request().url()).pathname.match(/\/img\/(\w+)\/(\d+)\.(\w+)$/)!;
    const type = format === 'avif' ? 'image/avif' : 'image/jpeg';
    const local = resolve(LOCAL_IMAGES_DIR, hash!, `${size}.${format}`);
    if (existsSync(local)) return route.fulfill({ body: readFileSync(local), contentType: type });

    const photo = photos.get(hash!);
    if (!photo) return route.fulfill({ response: served });
    const scale = Number(size) / Math.max(photo.width, photo.height);
    const image = sharp({
      create: {
        width: Math.round(photo.width * scale),
        height: Math.round(photo.height * scale),
        channels: 3,
        background: photo.colour,
      },
    });
    const body = await (format === 'avif' ? image.avif() : image.jpeg()).toBuffer();
    return route.fulfill({ body, contentType: type });
  }
}
