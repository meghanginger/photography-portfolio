# Photography site

Read `SPEC.md` first. It is the source of truth, including the safety rules in section 7.
It is private and ignored by git, so it exists only on the owner's laptop. Never commit it,
or copy its budget or plans into public files, commits or pull requests.

- `./check` runs everything that must pass. CI runs it on every pull request, and a Stop hook runs it at the end of a session, except on `main`, where the owner writes content.
- Site commands run from `site/`: `npm run dev`, `npm run build`, `npm run test:pages`.
- Node version is in `.nvmrc`. In a new shell: `. ~/.nvm/nvm.sh && nvm use`.
- On the owner's Mac use `/usr/bin/git`. The `git` on the PATH is from 2017.
- The repo is public. Never commit drafts, original photos or secrets.
- Look at the screenshots in `site/test-results/screenshots/` after changing the design.
- Deploying to production needs the owner's approval every time.
- `studio build` writes photos to `images/`, and `npm run dev` shows them. Tests answer photo requests with stand-ins when the real file is not on this computer, so they pass on GitHub too.
- Never read `~/.config/studio/.env`: it holds the R2 keys. Tests point studio at a temporary file instead.
- How essays and the about page place photos: `docs/writing.md`. Keep it in step with the layouts.
- New collections and publishing: the `/new-post` and `/publish` skills in `.claude/skills/`.
