import { defineConfig } from 'astro/config';
import { unified } from '@astrojs/markdown-remark';
import remarkDirective from 'remark-directive';
import vue from '@astrojs/vue';
import { loadManifest } from './src/lib/manifest.ts';
import { remarkPhotos } from './src/lib/remark-photos.ts';
import { localImages } from './src/lib/local-images.ts';
import { CONTENT_DIR, IMAGE_BASE, LOCAL_IMAGES_DIR, MANIFEST_PATH, SITE_URL } from './src/lib/settings.ts';

export default defineConfig({
  site: SITE_URL,
  output: 'static',
  trailingSlash: 'never',
  build: { format: 'file' },
  // Tests build broken content elsewhere, so it never mixes with the real site.
  outDir: process.env.OUT_DIR ?? './dist',
  cacheDir: process.env.CACHE_DIR ?? './node_modules/.astro',
  devToolbar: { enabled: false },
  integrations: [vue()],
  // When photos are served from this site, show studio's local output first.
  vite: { plugins: IMAGE_BASE.startsWith('/') ? [localImages(IMAGE_BASE, LOCAL_IMAGES_DIR)] : [] },
  markdown: {
    processor: unified({
      remarkPlugins: [
        remarkDirective,
        [
          remarkPhotos,
          {
            contentDir: CONTENT_DIR,
            imageBase: IMAGE_BASE,
            getManifest: () => loadManifest(MANIFEST_PATH),
          },
        ],
      ],
    }),
  },
});
