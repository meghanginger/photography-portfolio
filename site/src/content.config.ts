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

export const collections = { posts };
