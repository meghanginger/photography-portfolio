---
name: publish
description: Publish finished content (collections, portfolio, about page) to the live photography site. Use when the owner says publish, put live, go live or release content, such as "/publish winter-light".
---

# Publish content

`studio publish` builds the photos, uploads them to R2, then commits and pushes `content/` to `main`. That push starts a GitHub run, which deploys the site once the owner approves it.

## Before publishing

1. **Check the folder.** It must be on `main`, up to date (`git pull`), with nothing staged. `studio publish` refuses otherwise. If code changes are mixed in, stop and ask: code goes through a pull request, never `studio publish`.
2. **See what will go out.** Run `git status` and `git diff --stat -- content/`. List for the owner which collections, portfolio photos and about-page changes will be published.
3. **Drafts stay unpublished.** Collections with `draft: true` are skipped. If the owner named a collection to publish, show its `draft:` line and ask before changing it to `draft: false`. Change only that line.
4. **Check that it builds:** `studio build`, then `npm run build` in `site/`. Every photo needs alt text, and every photo named in the text needs its file. Fix any problem with the owner before going on.
5. **Get a clear yes.** Show the list from step 2 and ask: "Publish these to meghanavery.com?" Go on only after the owner says yes.

## Publishing

6. **Run `studio publish`.** It prints each photo it uploads, then the commit it pushes.
7. **Tell the owner it's waiting for them:**
   - The GitHub run is on the repository's Actions tab, or follow it with `gh run watch`.
   - Once the checks pass, they press **Review deployments**, tick `production`, then **Approve and deploy**.
   - The site updates a few minutes later.

Don't wait for the run or watch it after telling them. The owner follows it on GitHub.

## Rules

- Never read `~/.config/studio/.env`. `studio` reads the R2 keys itself.
- Never use `git push` yourself; `studio publish` pushes content only.
- Never approve a deployment, and never deploy with `cf deploy`. Going live is always the owner's decision.
- If `studio publish` fails, show its message and stop. Don't retry with different options.
