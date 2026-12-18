//! `studio publish`: runs `build`, uploads new images to R2, then commits
//! and pushes content only.
//!
//! Draft posts stay private: their photos are not uploaded, and neither the
//! posts nor their manifest entries are committed.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};
use object_store::aws::{AmazonS3, AmazonS3Builder};
use object_store::path::Path as ObjectPath;
use object_store::{Attribute, Attributes, ObjectStore, ObjectStoreExt, PutOptions};

use crate::build::{all_files_exist, build};
use crate::content::draft_slugs;
use crate::manifest::{Manifest, Photo, files_for};
use crate::settings::OUTPUT_DIR;

/// The branch the site deploys from. `publish` pushes only to it.
const BRANCH: &str = "main";

pub fn publish(root: &Path) -> Result<()> {
    let git = Git::new(root);
    git.check_ready()?;
    // Read the credentials before any slow work, so a missing one fails fast.
    let store = r2_from_env()?;

    build(root)?.print();

    let content = root.join("content");
    let drafts = draft_slugs(&content)?;
    let mut public = Manifest::load(&content.join("manifest.json"))?;
    public.photos.retain(|key, _| {
        !drafts
            .iter()
            .any(|slug| key.starts_with(&format!("posts/{slug}/")))
    });
    for slug in &drafts {
        println!("Skipping draft {slug}");
    }

    let runtime = tokio::runtime::Runtime::new()?;
    let uploaded = runtime.block_on(upload(
        &store,
        &root.join(OUTPUT_DIR),
        public.photos.values(),
    ))?;
    println!("Uploaded {uploaded} new photos to R2.");

    git.stage_content(&drafts, &public)?;
    if git.has_staged_changes()? {
        git.run(&["commit", "--quiet", "-m", "Publish content"])?;
        println!("Committed content.");
    } else {
        println!("No content changes to commit.");
    }
    git.push_content()?;
    Ok(())
}

/// The four settings `publish` needs.
const SETTINGS: [&str; 4] = [
    "R2_ACCOUNT_ID",
    "R2_BUCKET",
    "R2_ACCESS_KEY_ID",
    "R2_SECRET_ACCESS_KEY",
];

/// Where the owner keeps the R2 settings: outside the repo, so they can never
/// be committed. `STUDIO_ENV_FILE` replaces it; tests point it at a temporary file.
fn settings_file() -> Option<PathBuf> {
    match env::var_os("STUDIO_ENV_FILE") {
        Some(path) => Some(PathBuf::from(path)),
        None => env::home_dir().map(|home| home.join(".config/studio/.env")),
    }
}

/// Reads `NAME=value` lines. Blank lines, `#` comments, a leading `export `
/// and quotes around the value are allowed.
fn parse_settings(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| line.strip_prefix("export ").unwrap_or(line).split_once('='))
        .map(|(name, value)| {
            let value = value.trim();
            let unquoted = ['"', '\'']
                .iter()
                .find_map(|q| value.strip_prefix(*q)?.strip_suffix(*q))
                .unwrap_or(value);
            (name.trim().to_string(), unquoted.to_string())
        })
        .collect()
}

/// Loads the settings file, if there is one. A missing file is fine, because
/// the settings can also come from environment variables.
fn load_settings_file(path: &Path) -> Result<BTreeMap<String, String>> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(error) => {
            return Err(error).with_context(|| format!("reading {}", path.display()));
        }
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if std::fs::metadata(path)?.permissions().mode() & 0o077 != 0 {
            eprintln!(
                "Warning: other users on this computer can read {}. Fix it with: chmod 600 {}",
                path.display(),
                path.display()
            );
        }
    }
    Ok(parse_settings(&text))
}

/// Connects to R2. Each setting comes from an environment variable if one is
/// set and not empty, otherwise from the settings file.
/// `R2_ENDPOINT` replaces the address built from `R2_ACCOUNT_ID`; tests use it.
pub fn r2_from_env() -> Result<AmazonS3> {
    let path = settings_file();
    let file = match &path {
        Some(path) => load_settings_file(path)?,
        None => BTreeMap::new(),
    };
    let read = |name: &str| {
        let set = |v: &String| !v.is_empty();
        env::var(name)
            .ok()
            .filter(set)
            .or_else(|| file.get(name).cloned().filter(set))
    };
    let endpoint = read("R2_ENDPOINT").or_else(|| {
        read("R2_ACCOUNT_ID").map(|id| format!("https://{id}.r2.cloudflarestorage.com"))
    });
    let (Some(endpoint), Some(bucket), Some(key_id), Some(secret)) = (
        endpoint,
        read("R2_BUCKET"),
        read("R2_ACCESS_KEY_ID"),
        read("R2_SECRET_ACCESS_KEY"),
    ) else {
        let place = path.map_or("environment variables".to_string(), |p| {
            p.display().to_string()
        });
        bail!(
            "publish needs {} in {place}, one per line as NAME=value",
            SETTINGS.join(", ")
        );
    };
    AmazonS3Builder::new()
        .with_allow_http(endpoint.starts_with("http://"))
        .with_endpoint(endpoint)
        .with_region("auto")
        .with_bucket_name(bucket)
        .with_access_key_id(key_id)
        .with_secret_access_key(secret)
        .build()
        .context("setting up the R2 connection")
}

/// Uploads the files of every photo that R2 does not have yet, and returns
/// how many photos that was. Files go up in a fixed order with the largest
/// JPEG last, so if R2 has that file it has the whole photo.
pub async fn upload<'a>(
    store: &impl ObjectStore,
    output: &Path,
    photos: impl Iterator<Item = &'a Photo>,
) -> Result<usize> {
    let mut seen = BTreeSet::new();
    let mut uploaded = 0;
    for photo in photos {
        if !seen.insert(photo.hash.clone()) {
            continue;
        }
        let files = files_for(photo);
        let last = ObjectPath::from(files.last().unwrap().as_str());
        match store.head(&last).await {
            Ok(_) => continue,
            Err(object_store::Error::NotFound { .. }) => {}
            Err(error) => return Err(error).context("checking R2"),
        }
        if !all_files_exist(output, photo) {
            bail!(
                "the images for {} are not in {OUTPUT_DIR}/. Run publish on the computer that has the originals",
                photo.hash
            );
        }
        for file in &files {
            let bytes = std::fs::read(output.join(file))?;
            let content_type = if file.ends_with(".avif") {
                "image/avif"
            } else {
                "image/jpeg"
            };
            let attributes = Attributes::from_iter([
                (Attribute::ContentType, content_type),
                // The name changes whenever the image does, so it can be cached forever.
                (
                    Attribute::CacheControl,
                    "public, max-age=31536000, immutable",
                ),
            ]);
            let options = PutOptions {
                attributes,
                ..Default::default()
            };
            store
                .put_opts(&ObjectPath::from(file.as_str()), bytes.into(), options)
                .await
                .with_context(|| format!("uploading {file}"))?;
        }
        uploaded += 1;
    }
    Ok(uploaded)
}

struct Git {
    root: PathBuf,
}

impl Git {
    fn new(root: &Path) -> Git {
        Git {
            root: root.to_path_buf(),
        }
    }

    /// Runs git and returns what it printed.
    fn run(&self, args: &[&str]) -> Result<String> {
        self.run_with_input(args, None)
    }

    fn run_with_input(&self, args: &[&str], input: Option<&str>) -> Result<String> {
        let mut command = Command::new(git_program());
        command.current_dir(&self.root).args(args);
        command.stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        });
        let mut child = command
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        if let Some(text) = input {
            use std::io::Write;
            child.stdin.take().unwrap().write_all(text.as_bytes())?;
        }
        let output = child.wait_with_output()?;
        if !output.status.success() {
            bail!(
                "git {} failed: {}",
                args.join(" "),
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    /// Publishing commits to `main`, and nothing but content may be staged.
    fn check_ready(&self) -> Result<()> {
        let branch = self.run(&["symbolic-ref", "--short", "HEAD"])?;
        if branch != BRANCH {
            bail!(
                "publish commits to {BRANCH}, but this is {branch}. Switch with: git switch {BRANCH}"
            );
        }
        if self.has_staged_changes()? {
            bail!(
                "other changes are staged. Commit or unstage them first, so publish commits content only"
            );
        }
        self.unpushed_changes()?;
        Ok(())
    }

    /// Files changed by commits on this branch that the remote does not
    /// have yet. Fails if any is outside `content/`.
    fn unpushed_changes(&self) -> Result<Vec<String>> {
        self.run(&["fetch", "--quiet", "origin", BRANCH])?;
        let changed = self.run(&["diff", "--name-only", &format!("origin/{BRANCH}...HEAD")])?;
        let changed: Vec<String> = changed.lines().map(str::to_owned).collect();
        let outside: Vec<&str> = changed
            .iter()
            .map(String::as_str)
            .filter(|p| !p.starts_with("content/"))
            .collect();
        if !outside.is_empty() {
            bail!(
                "not publishing: commits on {BRANCH} that are not on GitHub change files outside content/: {}. Those go through a pull request",
                outside.join(", ")
            );
        }
        Ok(changed)
    }

    fn has_staged_changes(&self) -> Result<bool> {
        Ok(!self.run(&["diff", "--cached", "--name-only"])?.is_empty())
    }

    /// Stages everything in `content/` except drafts, and a manifest
    /// without drafts' photos. The manifest on disk keeps them for local previews.
    fn stage_content(&self, drafts: &[String], public: &Manifest) -> Result<()> {
        let mut pathspecs = vec![
            "content".to_string(),
            ":(exclude)content/manifest.json".to_string(),
        ];
        for slug in drafts {
            pathspecs.push(format!(":(exclude)content/posts/{slug}"));
        }
        let mut args = vec!["add", "--all", "--"];
        args.extend(pathspecs.iter().map(String::as_str));
        self.run(&args)?;

        let blob =
            self.run_with_input(&["hash-object", "-w", "--stdin"], Some(&public.to_json()))?;
        let entry = format!("100644,{blob},content/manifest.json");
        self.run(&["update-index", "--add", "--cacheinfo", &entry])?;
        Ok(())
    }

    /// Pushes, after checking every commit not yet pushed changes only `content/`.
    fn push_content(&self) -> Result<()> {
        if self.unpushed_changes()?.is_empty() {
            println!("Nothing to push.");
            return Ok(());
        }
        self.run(&["push", "--quiet", "origin", &format!("HEAD:{BRANCH}")])?;
        println!("Pushed to {BRANCH}.");
        Ok(())
    }
}

/// On the owner's Mac the `git` on the PATH is from 2017, so prefer Apple's.
pub fn git_program() -> &'static str {
    if cfg!(target_os = "macos") && Path::new("/usr/bin/git").exists() {
        "/usr/bin/git"
    } else {
        "git"
    }
}

#[cfg(test)]
mod tests {
    use super::parse_settings;

    #[test]
    fn settings_files_allow_comments_export_and_quotes() {
        let settings = parse_settings(
            "# R2\n\nR2_BUCKET=photos\nexport R2_ACCOUNT_ID = abc123\nR2_ACCESS_KEY_ID=\"key\"\nR2_SECRET_ACCESS_KEY='a=b'\nnot a setting\n",
        );
        assert_eq!(settings["R2_BUCKET"], "photos");
        assert_eq!(settings["R2_ACCOUNT_ID"], "abc123");
        assert_eq!(settings["R2_ACCESS_KEY_ID"], "key");
        assert_eq!(settings["R2_SECRET_ACCESS_KEY"], "a=b");
        assert_eq!(settings.len(), 4);
    }
}
