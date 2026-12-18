//! `studio new <slug>`: creates a post folder with a filled-in template.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

/// Creates `content/posts/<slug>/index.md` and returns its path.
pub fn new_post(root: &Path, slug: &str, today: jiff::civil::Date) -> Result<PathBuf> {
    check_slug(slug)?;
    let folder = root.join("content").join("posts").join(slug);
    if folder.exists() {
        bail!("{} already exists", folder.display());
    }
    fs::create_dir_all(&folder).with_context(|| format!("creating {}", folder.display()))?;
    let file = folder.join("index.md");
    fs::write(&file, template(&title_from_slug(slug), today))
        .with_context(|| format!("writing {}", file.display()))?;
    Ok(file)
}

/// Slugs become URLs, so allow only lower-case letters, digits and single hyphens.
fn check_slug(slug: &str) -> Result<()> {
    let allowed = slug
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if slug.is_empty()
        || !allowed
        || slug.starts_with('-')
        || slug.ends_with('-')
        || slug.contains("--")
    {
        bail!(
            "`{slug}` is not a valid slug: use lower-case letters, digits and single hyphens, such as winter-light"
        );
    }
    Ok(())
}

/// `winter-light` becomes `Winter light`.
fn title_from_slug(slug: &str) -> String {
    let words = slug.replace('-', " ");
    let mut chars = words.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

fn template(title: &str, date: jiff::civil::Date) -> String {
    format!(
        r#"---
title: {title}
date: {date}
summary: One or two sentences for the homepage.
cover: 01.jpg
draft: true
---

Write the essay here. Camera, film and print details go in the text.

:::full
![Describe the photo for someone who cannot see it](01.jpg "Optional caption")
:::
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles() {
        assert_eq!(title_from_slug("winter-light"), "Winter light");
        assert_eq!(title_from_slug("2027"), "2027");
    }

    #[test]
    fn slugs() {
        assert!(check_slug("winter-light-2").is_ok());
        for bad in ["", "Winter", "a b", "-a", "a-", "a--b", "../x", "é"] {
            assert!(check_slug(bad).is_err(), "{bad} should be refused");
        }
    }
}
