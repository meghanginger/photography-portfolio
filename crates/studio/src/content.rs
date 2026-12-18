//! Finding things in `content/`: photos, posts, drafts and which photos the
//! text refers to.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use saphyr::{LoadableYamlNode, YamlOwned as Yaml};

use crate::settings::PHOTO_EXTENSIONS;

/// The repo root is the nearest folder, from `start` upwards, that holds `content/`.
pub fn find_root(start: &Path) -> Result<PathBuf> {
    for dir in start.ancestors() {
        if dir.join("content").is_dir() {
            return Ok(dir.to_path_buf());
        }
    }
    bail!(
        "no content/ folder found in {} or any folder above it",
        start.display()
    )
}

/// An original photo on disk.
#[derive(Debug, Clone)]
pub struct Original {
    /// The manifest key: the path inside `content/`, with forward slashes.
    pub key: String,
    pub path: PathBuf,
}

/// Every original photo in a post folder, `content/portfolio/` or
/// `content/about/`, sorted by key.
pub fn find_originals(content: &Path) -> Result<Vec<Original>> {
    let mut folders = Vec::new();
    for slug in post_slugs(content)? {
        folders.push(format!("posts/{slug}"));
    }
    for folder in ["portfolio", "about"] {
        if content.join(folder).is_dir() {
            folders.push(folder.to_string());
        }
    }

    let mut originals = Vec::new();
    for folder in folders {
        for entry in read_dir_sorted(&content.join(&folder))? {
            if entry.is_file() && is_photo(&entry) {
                let name = entry.file_name().unwrap().to_string_lossy();
                originals.push(Original {
                    key: format!("{folder}/{name}"),
                    path: entry,
                });
            }
        }
    }
    originals.sort_by(|a, b| a.key.cmp(&b.key));
    Ok(originals)
}

fn is_photo(path: &Path) -> bool {
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase());
    ext.is_some_and(|ext| PHOTO_EXTENSIONS.contains(&ext.as_str()))
}

fn read_dir_sorted(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        paths.push(entry?.path());
    }
    paths.sort();
    Ok(paths)
}

/// Names of the folders in `content/posts/` that hold an `index.md`.
pub fn post_slugs(content: &Path) -> Result<Vec<String>> {
    let posts = content.join("posts");
    if !posts.is_dir() {
        return Ok(Vec::new());
    }
    let mut slugs = Vec::new();
    for dir in read_dir_sorted(&posts)? {
        if dir.join("index.md").is_file() {
            slugs.push(dir.file_name().unwrap().to_string_lossy().into_owned());
        }
    }
    Ok(slugs)
}

/// Slugs of posts marked `draft: true`.
pub fn draft_slugs(content: &Path) -> Result<Vec<String>> {
    let mut drafts = Vec::new();
    for slug in post_slugs(content)? {
        let file = content.join("posts").join(&slug).join("index.md");
        let text =
            fs::read_to_string(&file).with_context(|| format!("reading {}", file.display()))?;
        if is_draft(&text).with_context(|| format!("in {}", file.display()))? {
            drafts.push(slug);
        }
    }
    Ok(drafts)
}

/// Reads `draft:` from a post's front matter.
pub fn is_draft(markdown: &str) -> Result<bool> {
    let front = front_matter(markdown)?;
    match front.as_mapping_get("draft").and_then(Yaml::as_bool) {
        Some(draft) => Ok(draft),
        None => bail!("front matter needs `draft: true` or `draft: false`"),
    }
}

/// Parses the YAML between the opening `---` line and the next `---` line.
fn front_matter(markdown: &str) -> Result<Yaml> {
    let mut lines = markdown.lines();
    if lines.next().map(str::trim_end) != Some("---") {
        bail!("the file must start with a `---` line");
    }
    let mut yaml = String::new();
    for line in lines {
        if line.trim_end() == "---" {
            return parse_yaml(&yaml);
        }
        yaml.push_str(line);
        yaml.push('\n');
    }
    bail!("the front matter has no closing `---` line")
}

fn parse_yaml(text: &str) -> Result<Yaml> {
    let docs = Yaml::load_from_str(text).context("invalid YAML")?;
    // An empty file has no documents; treat it as an empty value.
    Ok(docs.into_iter().next().unwrap_or(Yaml::BadValue))
}

/// Every manifest key the text refers to: covers and image links in posts,
/// entries in `portfolio.yaml`, and image links on the about page.
pub fn referenced_keys(content: &Path) -> Result<BTreeSet<String>> {
    let mut keys = BTreeSet::new();
    for slug in post_slugs(content)? {
        let file = content.join("posts").join(&slug).join("index.md");
        let text = fs::read_to_string(&file)?;
        if let Some(cover) = front_matter(&text).ok().and_then(|f| {
            f.as_mapping_get("cover")
                .and_then(Yaml::as_str)
                .map(str::to_owned)
        }) {
            keys.insert(format!("posts/{slug}/{cover}"));
        }
        for name in image_links(&text) {
            keys.insert(format!("posts/{slug}/{name}"));
        }
    }
    for name in portfolio_files(content)? {
        keys.insert(format!("portfolio/{name}"));
    }
    let about = content.join("about").join("index.md");
    if about.is_file() {
        for name in image_links(&fs::read_to_string(&about)?) {
            keys.insert(format!("about/{name}"));
        }
    }
    Ok(keys)
}

/// The targets of Markdown image links, `![alt](target "caption")`.
fn image_links(markdown: &str) -> Vec<String> {
    let mut links = Vec::new();
    let mut rest = markdown;
    while let Some(start) = rest.find("![") {
        rest = &rest[start + 2..];
        let Some(close) = rest.find("](") else { break };
        let after = &rest[close + 2..];
        let target: String = after
            .chars()
            .take_while(|c| !c.is_whitespace() && *c != ')')
            .collect();
        if !target.is_empty() {
            links.push(target);
        }
        rest = after;
    }
    links
}

/// File names listed in `content/portfolio/portfolio.yaml`, in order.
///
/// The file is a list. Each item is either a file name, or a map with a
/// `file` key and any other keys the site wants, such as `alt`.
pub fn portfolio_files(content: &Path) -> Result<Vec<String>> {
    let path = content.join("portfolio").join("portfolio.yaml");
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(&path)?;
    let yaml = parse_yaml(&text).with_context(|| format!("in {}", path.display()))?;
    let Some(items) = yaml.as_vec() else {
        if yaml.is_null() || yaml.is_badvalue() {
            return Ok(Vec::new());
        }
        bail!("{} must be a list of photos", path.display());
    };
    let mut files = Vec::new();
    for item in items {
        let file = item
            .as_str()
            .or_else(|| item.as_mapping_get("file").and_then(Yaml::as_str));
        match file {
            Some(file) => files.push(file.to_string()),
            None => bail!("{}: every item needs a file name", path.display()),
        }
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_draft_flag() {
        assert!(is_draft("---\ntitle: A\ndraft: true\n---\nText").unwrap());
        assert!(!is_draft("---\ntitle: A\ndraft: false\n---\n").unwrap());
        assert!(is_draft("---\ntitle: A\n---\n").is_err());
        assert!(is_draft("no front matter").is_err());
    }

    #[test]
    fn finds_image_links() {
        let text = "![Alt](01.jpg \"Caption\")\n:::pair\n![A](02.jpg)\n![](03.jpg)\n:::\n[not a photo](x.jpg)";
        assert_eq!(image_links(text), ["01.jpg", "02.jpg", "03.jpg"]);
    }
}
