import { defineCollection } from 'astro:content';
import { glob } from 'astro/loaders';
import { z } from 'astro/zod';
import { CONTENT_DIR } from './lib/settings.ts';

const posts = defineCollection({
  loader: glob({
    base: `${CONTENT_DIR}/posts`,
    pattern: '*/index.md',
    generateId: ({ entry }) => entry.split('/')[0]!,
  }),
  schema: z.strictObject({
    title: z.string().trim().min(1),
    date: z.coerce.date(),
    summary: z.string().trim().min(1),
    cover: z.string().trim().min(1),
    draft: z.boolean(),
  }),
});

// The about page: content/about/index.md, with its photos beside it. They go in
// the manifest as "about/<file>", the way an essay's go in as "posts/<slug>/<file>".
const pages = defineCollection({
  loader: glob({ base: `${CONTENT_DIR}/about`, pattern: 'index.md', generateId: () => 'about' }),
  schema: z.strictObject({
    title: z.string().trim().min(1),
    description: z.string().trim().min(1),
  }),
});

export const collections = { posts, pages };
