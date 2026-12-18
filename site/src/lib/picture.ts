import type { Photo } from './manifest.ts';

export type Layout = 'column' | 'full' | 'pair' | 'grid' | 'portfolio';

/** How wide each layout is on screen, so browsers download a sensible size. */
const DISPLAY_WIDTH: Record<Layout, string> = {
  column: '(min-width: 760px) 680px, calc(100vw - 40px)',
  full: '(min-width: 1240px) 1200px, calc(100vw - 40px)',
  pair: '(min-width: 1240px) 590px, (min-width: 640px) 50vw, calc(100vw - 40px)',
  grid: '(min-width: 1240px) 400px, (min-width: 640px) 33vw, calc(100vw - 40px)',
  portfolio: '(min-width: 1240px) 1200px, calc(100vw - 40px)',
};

/**
 * Manifest sizes measure the long edge, but `srcset` needs widths, so a
 * portrait photo at size 1200 is really only 800 or so pixels wide.
 */
function srcset(photo: Photo, base: string, extension: 'avif' | 'jpg'): string {
  const longEdge = Math.max(photo.width, photo.height);
  return photo.sizes
    .map((size) => {
      const width = Math.round((photo.width * size) / longEdge);
      return `${base}/${photo.hash}/${size}.${extension} ${width}w`;
    })
    .join(', ');
}

export function pictureData(photo: Photo, layout: Layout, base: string) {
  const largest = Math.max(...photo.sizes);
  return {
    sizes: DISPLAY_WIDTH[layout],
    avif: srcset(photo, base, 'avif'),
    jpg: srcset(photo, base, 'jpg'),
    src: `${base}/${photo.hash}/${largest}.jpg`,
    width: photo.width,
    height: photo.height,
    ratio: (photo.width / photo.height).toFixed(4),
    colour: photo.colour,
  };
}
