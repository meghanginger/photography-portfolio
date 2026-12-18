import { getCollection, type CollectionEntry } from 'astro:content';
import { SHOW_DRAFTS } from './settings.ts';

export type Post = CollectionEntry<'posts'>;

/** Essays, newest first. */
export async function getPosts(): Promise<Post[]> {
  const posts = await getCollection('posts', ({ data }) => SHOW_DRAFTS || !data.draft);
  return posts.sort((a, b) => b.data.date.getTime() - a.data.date.getTime());
}

const format = new Intl.DateTimeFormat('en-GB', { dateStyle: 'long', timeZone: 'UTC' });
export const formatDate = (date: Date) => format.format(date);
export const isoDate = (date: Date) => date.toISOString().slice(0, 10);
