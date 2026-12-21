---
name: new-post
description: Start a new collection (an essay with photos) on the photography site. Use when the owner wants to create, start or set up a new collection or post, such as "/new-post winter-light".
---

# Start a new collection

Collections are the site's essays: `content/posts/<slug>/index.md` with the photos beside it. Visitors see them under "Collections"; the code and folders still call them posts.

## Steps

1. **Pick the slug.** Use the argument if one was given. Otherwise ask for a short title and turn it into lowercase words joined by hyphens, such as `winter-light`. It becomes the address: `meghanavery.com/posts/<slug>`. Don't create it if `content/posts/<slug>/` already exists.
2. **Make sure the main folder is on `main`,** with `git status`. A collection is content, not code, so it isn't made on a branch.
3. **Create it:** `studio new <slug>`. That writes `content/posts/<slug>/index.md` from the template, with `draft: true` and today's date.
4. **Ask the owner for:**
   - the title;
   - a one-sentence summary for the Collections page;
   - which photo is the cover;
   - the photos, in order, each with its alt text (what it shows, for people who can't see it), and an optional caption.

   Fill in the front matter with their answers. Write the body only from their words; never invent the text of a collection.
5. **Place the photos** using the layouts in `docs/writing.md`: one per line by default, or `:::full`, `:::pair` and `:::grid` blocks. Refer to each photo by its file name.
6. **Remind the owner to put the photo files** in `content/posts/<slug>/`, named as in the text. Ask them to give the files names that describe the photo, not camera names like `DSC_1234.tif`.
7. **Once the photos are there, run `studio build`** and fix anything it reports, such as a name in the text with no matching file.
8. **Tell the owner how to preview:** `npm run dev` in `site/`, then open `http://localhost:4321/posts/<slug>`. Drafts show in the preview and nowhere else.

## Rules

- Leave `draft: true`. Only the owner decides when a collection goes public, through `/publish`.
- Never commit or push. Collection text and photos are published only by `studio publish`.
- Never read `~/.config/studio/.env`.
