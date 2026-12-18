//! `content/manifest.json`, the contract between `studio` and the site.
//! Its format is fixed in SPEC.md section 4.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub version: u32,
    /// Keyed by path inside `content/`, such as `posts/winter-light/01.jpg`.
    /// A BTreeMap keeps keys sorted, so the file is the same on every run.
    pub photos: BTreeMap<String, Photo>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Photo {
    pub hash: String,
    /// Width and height of the largest public size.
    pub width: u32,
    pub height: u32,
    /// Placeholder shown while loading, such as `#6b6a68`.
    pub colour: String,
    pub sizes: Vec<u32>,
}

impl Default for Manifest {
    fn default() -> Self {
        Manifest {
            version: 1,
            photos: BTreeMap::new(),
        }
    }
}

impl Manifest {
    /// Reads the manifest, or returns an empty one if the file is missing.
    pub fn load(path: &Path) -> Result<Manifest> {
        if !path.exists() {
            return Ok(Manifest::default());
        }
        let text =
            fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        let manifest: Manifest = serde_json::from_str(&text)
            .with_context(|| format!("{} is not a valid manifest", path.display()))?;
        if manifest.version != 1 {
            bail!(
                "{} has version {}, but studio only knows version 1",
                path.display(),
                manifest.version
            );
        }
        Ok(manifest)
    }

    /// The file's text: two-space indents and a final newline.
    pub fn to_json(&self) -> String {
        let mut text = serde_json::to_string_pretty(self).expect("a manifest always serialises");
        text.push('\n');
        text
    }

    /// Writes the manifest only if its text changed. Returns whether it did.
    pub fn save(&self, path: &Path) -> Result<bool> {
        let text = self.to_json();
        if fs::read_to_string(path).ok().as_deref() == Some(text.as_str()) {
            return Ok(false);
        }
        fs::write(path, text).with_context(|| format!("writing {}", path.display()))?;
        Ok(true)
    }
}

/// The files `build` writes for one photo, as paths inside the output folder.
/// They are also the object names in R2.
pub fn files_for(photo: &Photo) -> Vec<String> {
    let mut files = Vec::new();
    for size in &photo.sizes {
        for ext in ["avif", "jpg"] {
            files.push(format!("{}/{size}.{ext}", photo.hash));
        }
    }
    files
}
