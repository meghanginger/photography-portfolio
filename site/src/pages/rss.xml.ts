import rss from '@astrojs/rss';
import type { APIContext } from 'astro';
import { getPosts } from '../lib/posts.ts';
import { SITE_NAME } from '../lib/settings.ts';

/** A feed of essays. Drafts are always left out, even in preview builds. */
export async function GET(context: APIContext) {
  const posts = (await getPosts()).filter((post) => !post.data.draft);
  return rss({
    title: SITE_NAME,
    description: 'Photographs and collections by Meghan Avery.',
    site: context.site!,
    trailingSlash: false,
    customData: '<language>en-gb</language>',
    items: posts.map((post) => ({
      title: post.data.title,
      description: post.data.summary,
      pubDate: post.data.date,
      link: `/posts/${post.id}`,
    })),
  });
}
