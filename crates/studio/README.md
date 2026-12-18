# studio

The command-line tool that publishes the photography site.

```sh
cargo install --path crates/studio   # once, and again after changes
studio new winter-light              # content/posts/winter-light/index.md, as a draft
studio build                         # makes images for new or changed photos
studio publish                       # build, upload to R2, commit and push content
```

Run it anywhere inside the repo. It finds the folder that holds `content/`.

## build

- Reads every JPEG, PNG and TIFF in a post folder, in `content/portfolio/` and in `content/about/`.
- Writes `images/<hash>/<size>.avif` and `.jpg` (git ignores `images/`) and updates `content/manifest.json`.
- The hash covers the original and the settings in `src/settings.rs`. A photo whose hash and files are already there takes no work.
- A manifest entry stays while a post, `portfolio.yaml` or the about page still uses it, even without the original on this computer. Otherwise it is removed.

`portfolio.yaml` is a list. Each item is a file name or a map with a `file` key:

```yaml
- file: 01.jpg
  alt: Frost on a gate
- 02.jpg
```

## publish

Needs four settings. Keep them in `~/.config/studio/.env`, outside the repo, one per line:

```sh
R2_ACCOUNT_ID=...          # Cloudflare account ID
R2_BUCKET=...              # bucket name
R2_ACCESS_KEY_ID=...       # from an R2 API token limited to that bucket,
R2_SECRET_ACCESS_KEY=...   # with object read and write
```

Make it readable only by you with `chmod 600 ~/.config/studio/.env`. An environment variable with the same name overrides the file, and `STUDIO_ENV_FILE` points studio at a different file.

It must run on `main` with nothing else staged, and stops if unpushed commits change anything outside `content/`.
Draft posts are skipped: their photos are not uploaded, and neither the posts nor their manifest entries are committed.
The `manifest.json` on disk keeps drafts for local previews, so git shows it as changed while a draft exists.

## Tests

`cargo test` uses the fixture photos in `tests/fixtures/`, a fake R2 server and a local git remote. Nothing touches the network.
To remake the fixtures: `cargo test -p studio --test make_fixtures -- --ignored`.
