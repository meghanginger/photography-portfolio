//! `studio build`: processes new or changed photos and updates the manifest.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use crate::content::{find_originals, portfolio_files, referenced_keys};
use crate::images::{photo_hash, process};
use crate::manifest::{Manifest, Photo, files_for};
use crate::settings::OUTPUT_DIR;

/// What a build did.
#[derive(Debug, Default)]
pub struct Report {
    /// Keys of photos whose images were made on this run.
    pub processed: Vec<String>,
    /// Number of photos that needed no work.
    pub unchanged: usize,
    /// Keys removed from the manifest.
    pub removed: Vec<String>,
    /// Keys kept although their original is not on this computer.
    pub kept_without_original: Vec<String>,
    pub manifest_changed: bool,
}

pub fn build(root: &Path) -> Result<Report> {
    let content = root.join("content");
    let output = root.join(OUTPUT_DIR);
    let manifest_path = content.join("manifest.json");
    let old = Manifest::load(&manifest_path)?;

    // Entries already built, by hash, so a photo that was renamed or copied
    // into a second post is not processed again.
    let mut by_hash: HashMap<String, Photo> = HashMap::new();
    for photo in old.photos.values() {
        by_hash.insert(photo.hash.clone(), photo.clone());
    }

    let mut report = Report::default();
    let mut new = Manifest::default();

    for original in find_originals(&content)? {
        let bytes = fs::read(&original.path)
            .with_context(|| format!("reading {}", original.path.display()))?;
        let hash = photo_hash(&bytes);

        if let Some(done) = by_hash.get(&hash)
            && all_files_exist(&output, done)
        {
            new.photos.insert(original.key, done.clone());
            report.unchanged += 1;
            continue;
        }

        println!("Processing {}", original.key);
        let processed =
            process(&bytes).with_context(|| format!("processing {}", original.path.display()))?;
        let photo = Photo {
            hash: hash.clone(),
            width: processed.width,
            height: processed.height,
            colour: processed.colour,
            sizes: processed.renditions.iter().map(|r| r.size).collect(),
        };
        for rendition in &processed.renditions {
            write_file(
                &output,
                &format!("{hash}/{}.avif", rendition.size),
                &rendition.avif,
            )?;
            write_file(
                &output,
                &format!("{hash}/{}.jpg", rendition.size),
                &rendition.jpeg,
            )?;
        }
        by_hash.insert(hash, photo.clone());
        new.photos.insert(original.key.clone(), photo);
        report.processed.push(original.key);
    }

    // An entry whose original is missing is kept while the text still refers
    // to it. Originals are not in git, so a fresh clone has none, and
    // dropping those entries would break every page.
    let referenced = referenced_keys(&content)?;
    for (key, photo) in &old.photos {
        if new.photos.contains_key(key) {
            continue;
        }
        if referenced.contains(key) {
            new.photos.insert(key.clone(), photo.clone());
            report.kept_without_original.push(key.clone());
        } else {
            report.removed.push(key.clone());
        }
    }

    for name in portfolio_files(&content)? {
        let key = format!("portfolio/{name}");
        if !new.photos.contains_key(&key) {
            eprintln!(
                "Warning: portfolio.yaml lists {name}, but content/portfolio/ has no such photo"
            );
        }
    }

    report.manifest_changed = new.save(&manifest_path)?;
    Ok(report)
}

pub fn all_files_exist(output: &Path, photo: &Photo) -> bool {
    files_for(photo)
        .iter()
        .all(|file| output.join(file).is_file())
}

/// Writes to a temporary name first, so a half-written file never looks finished.
fn write_file(output: &Path, name: &str, bytes: &[u8]) -> Result<()> {
    let path = output.join(name);
    fs::create_dir_all(path.parent().unwrap())?;
    let temporary = path.with_extension("partial");
    fs::write(&temporary, bytes).with_context(|| format!("writing {}", temporary.display()))?;
    fs::rename(&temporary, &path)?;
    Ok(())
}

impl Report {
    pub fn print(&self) {
        for key in &self.removed {
            println!(
                "Removed {key} from the manifest: the photo and every reference to it are gone"
            );
        }
        for key in &self.kept_without_original {
            println!(
                "Kept {key}: its original is not on this computer, but the text still uses it"
            );
        }
        println!(
            "{} processed, {} unchanged. Manifest {}.",
            self.processed.len(),
            self.unchanged,
            if self.manifest_changed {
                "updated"
            } else {
                "unchanged"
            }
        );
    }
}
