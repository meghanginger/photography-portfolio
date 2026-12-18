//! Helpers shared by the integration tests.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

pub fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// An empty repo folder with `content/posts/`.
pub fn empty_site() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("content/posts")).unwrap();
    dir
}

/// Adds a post that shows the given fixtures, copied in under the same names.
pub fn add_post(root: &Path, slug: &str, draft: bool, photos: &[&str]) {
    let folder = root.join("content/posts").join(slug);
    fs::create_dir_all(&folder).unwrap();
    let mut text = format!(
        "---\ntitle: {slug}\ndate: 2027-01-10\nsummary: Test.\ncover: {}\ndraft: {draft}\n---\n\n",
        photos[0]
    );
    for photo in photos {
        fs::copy(fixture(photo), folder.join(photo)).unwrap();
        text.push_str(&format!("![A test photo]({photo})\n\n"));
    }
    fs::write(folder.join("index.md"), text).unwrap();
}

/// The settings file studio reads in tests. See `studio_with_env`.
pub fn settings_file(root: &Path) -> PathBuf {
    root.join(".git/studio.env")
}

/// Runs the studio program.
pub fn studio(root: &Path, args: &[&str]) -> Output {
    studio_with_env(root, args, &[])
}

pub fn studio_with_env(root: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_studio"));
    command.arg("--root").arg(root).args(args);
    for name in [
        "R2_ENDPOINT",
        "R2_ACCOUNT_ID",
        "R2_BUCKET",
        "R2_ACCESS_KEY_ID",
        "R2_SECRET_ACCESS_KEY",
    ] {
        command.env_remove(name);
    }
    // Never the owner's real settings file: one inside this test's own folder,
    // which only exists if the test writes it. It sits in .git so it is
    // never mistaken for content.
    command.env("STUDIO_ENV_FILE", settings_file(root));
    command.envs(env.iter().copied());
    command.output().unwrap()
}

/// Runs studio and fails the test with its output if it fails.
pub fn studio_ok(root: &Path, args: &[&str]) -> String {
    let output = studio(root, args);
    assert_success(&output);
    String::from_utf8(output.stdout).unwrap()
}

pub fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "studio failed\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

pub fn manifest(root: &Path) -> serde_json::Value {
    serde_json::from_str(&fs::read_to_string(root.join("content/manifest.json")).unwrap()).unwrap()
}

/// Decodes an output file.
pub fn output_image(
    root: &Path,
    entry: &serde_json::Value,
    size: u64,
    ext: &str,
) -> image::DynamicImage {
    let path = output_path(root, entry, size, ext);
    image::ImageReader::open(&path)
        .unwrap()
        .with_guessed_format()
        .unwrap()
        .decode()
        .unwrap()
}

pub fn output_path(root: &Path, entry: &serde_json::Value, size: u64, ext: &str) -> PathBuf {
    root.join("images")
        .join(entry["hash"].as_str().unwrap())
        .join(format!("{size}.{ext}"))
}

/// Width and height of an AVIF file. Decoding AVIF pixels would need a C
/// library, so tests read the size from the file's structure instead.
pub fn avif_dimensions(bytes: &[u8]) -> (u32, u32) {
    let avif = avif_parse::read_avif(&mut std::io::Cursor::new(bytes)).unwrap();
    let meta = avif.primary_item_metadata().unwrap();
    (meta.max_frame_width.get(), meta.max_frame_height.get())
}
