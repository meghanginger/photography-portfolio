import { createReadStream, statSync } from 'node:fs';
import { extname, resolve, sep } from 'node:path';
import type { Connect, Plugin } from 'vite';

const TYPES: Record<string, string> = { '.avif': 'image/avif', '.jpg': 'image/jpeg' };

/**
 * Lets `npm run dev` show the photos `studio build` made, from `images/` at
 * the root of the repo. Requests for anything not there fall through to
 * `site/public`, which holds the placeholders. Production never uses this:
 * it loads photos from R2.
 */
export function localImages(base: string, folder: string): Plugin {
  const serve: Connect.NextHandleFunction = (request, response, next) => {
    const path = decodeURIComponent((request.url ?? '').split('?')[0]!);
    if (!path.startsWith(`${base}/`)) return next();
    const file = resolve(folder, `.${path.slice(base.length)}`);
    const type = TYPES[extname(file)];
    if (!type || !file.startsWith(folder + sep)) return next();
    try {
      if (!statSync(file).isFile()) return next();
    } catch {
      return next();
    }
    response.setHeader('Content-Type', type);
    response.setHeader('Cache-Control', 'no-cache');
    createReadStream(file).pipe(response);
  };
  return {
    name: 'local-images',
    configureServer: (server) => void server.middlewares.use(serve),
    configurePreviewServer: (server) => void server.middlewares.use(serve),
  };
}
