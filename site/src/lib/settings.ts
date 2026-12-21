import { resolve } from 'node:path';

export const SITE_NAME = 'Meghan Avery';
export const SITE_URL = 'https://meghanavery.com';

/**
 * Where photos are served from. Set IMAGE_BASE when building to change it,
 * for example IMAGE_BASE=https://img.meghanavery.com for production. The
 * default, /img, serves studio's output from images/ in `npm run dev`, and
 * is what the tests use, so they never depend on R2 being online.
 */
export const IMAGE_BASE = imageBase(process.env.IMAGE_BASE || '/img');

function imageBase(value: string): string {
  if (!/^(\/|https:\/\/)/.test(value) || value.endsWith('/')) {
    throw new Error(`IMAGE_BASE must start with "/" or "https://" and not end with "/", found "${value}".`);
  }
  return value;
}

/** Where `studio build` writes photos. The local site shows them from here. */
export const LOCAL_IMAGES_DIR = resolve(process.env.LOCAL_IMAGES_DIR ?? '../images');

/** Tests point this at folders of deliberately broken content. */
export const CONTENT_DIR = resolve(process.env.CONTENT_DIR ?? '../content');

export const MANIFEST_PATH = resolve(CONTENT_DIR, 'manifest.json');

/** Drafts show in `npm run dev`, or in a build run with SHOW_DRAFTS=1. */
export const SHOW_DRAFTS = process.env.SHOW_DRAFTS === '1' || process.env.NODE_ENV === 'development';
