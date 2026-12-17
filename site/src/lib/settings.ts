import { resolve } from 'node:path';

export const SITE_NAME = 'Meghan Avery';
export const SITE_URL = 'https://meghanavery.com';

/**
 * Where photos are served from. Milestone 1 serves placeholders from the site
 * itself. From milestone 2 this becomes https://img.meghanavery.com.
 */
export const IMAGE_BASE = '/img';

/** Tests point this at folders of deliberately broken content. */
export const CONTENT_DIR = resolve(process.env.CONTENT_DIR ?? '../content');

export const MANIFEST_PATH = resolve(CONTENT_DIR, 'manifest.json');

/** Drafts show in `npm run dev`, or in a build run with SHOW_DRAFTS=1. */
export const SHOW_DRAFTS = process.env.SHOW_DRAFTS === '1' || process.env.NODE_ENV === 'development';
