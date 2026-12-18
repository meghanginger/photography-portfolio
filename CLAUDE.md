# Photography site

Read `SPEC.md` first. It is the source of truth, including the safety rules in section 7.
It is private and ignored by git, so it exists only on the owner's laptop. Never commit it,
or copy its budget or plans into public files, commits or pull requests.

- `./check` runs everything that must pass. A Stop hook and CI run the same command.
- Site commands run from `site/`: `npm run dev`, `npm run build`, `npm run test:pages`.
- Node version is in `.nvmrc`. In a new shell: `. ~/.nvm/nvm.sh && nvm use`.
- On the owner's Mac use `/usr/bin/git`. The `git` on the PATH is from 2017.
- The repo is public. Never commit drafts, original photos or secrets.
- Look at the screenshots in `site/test-results/screenshots/` after changing the design.
- Deploying to production needs the owner's approval every time.
- Until milestone 2, `npm run placeholders` makes the photos and `content/manifest.json`.
