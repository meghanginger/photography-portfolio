//! `studio publish` against a fake R2 on this computer and a local git
//! remote. Nothing here touches the network.
mod common;

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;

use common::{add_post, assert_success, empty_site, settings_file, studio_with_env};

/// A stand-in for R2: answers the S3 requests studio makes (HEAD and PUT)
/// and keeps uploaded objects in memory.
struct FakeR2 {
    endpoint: String,
    objects: Arc<Mutex<HashMap<String, Object>>>,
}

#[derive(Clone)]
struct Object {
    body: Vec<u8>,
    content_type: String,
    cache_control: String,
    signed: bool,
}

impl FakeR2 {
    fn start() -> FakeR2 {
        let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let endpoint = format!("http://{}", server.server_addr().to_ip().unwrap());
        let objects: Arc<Mutex<HashMap<String, Object>>> = Arc::default();
        let store = objects.clone();
        thread::spawn(move || {
            for mut request in server.incoming_requests() {
                let headers: HashMap<String, String> = request
                    .headers()
                    .iter()
                    .map(|h| {
                        (
                            h.field.as_str().as_str().to_lowercase(),
                            h.value.to_string(),
                        )
                    })
                    .collect();
                let header = |name: &str| headers.get(name).cloned().unwrap_or_default();
                let key = request.url().trim_start_matches('/').to_string();
                let response = match request.method() {
                    tiny_http::Method::Put => {
                        let mut object = Object {
                            body: Vec::new(),
                            content_type: header("content-type"),
                            cache_control: header("cache-control"),
                            signed: header("authorization").starts_with("AWS4-HMAC-SHA256"),
                        };
                        request.as_reader().read_to_end(&mut object.body).unwrap();
                        store.lock().unwrap().insert(key, object);
                        tiny_http::Response::empty(200).with_header(h("ETag", "\"1\""))
                    }
                    tiny_http::Method::Head => match store.lock().unwrap().get(&key) {
                        Some(object) => tiny_http::Response::empty(200)
                            .with_header(h("ETag", "\"1\""))
                            .with_header(h("Last-Modified", "Fri, 18 Dec 2026 12:00:00 GMT"))
                            .with_header(h("Content-Length", &object.body.len().to_string())),
                        None => tiny_http::Response::empty(404),
                    },
                    _ => tiny_http::Response::empty(405),
                };
                let _ = request.respond(response);
            }
        });
        FakeR2 { endpoint, objects }
    }

    fn env(&self) -> Vec<(&str, &str)> {
        vec![
            ("R2_ENDPOINT", self.endpoint.as_str()),
            ("R2_BUCKET", "photos"),
            ("R2_ACCESS_KEY_ID", "test-key"),
            ("R2_SECRET_ACCESS_KEY", "test-secret"),
        ]
    }

    fn keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = self.objects.lock().unwrap().keys().cloned().collect();
        keys.sort();
        keys
    }
}

fn h(name: &str, value: &str) -> tiny_http::Header {
    tiny_http::Header::from_bytes(name.as_bytes(), value.as_bytes()).unwrap()
}

fn git(dir: &Path, args: &[&str]) -> String {
    let program = if cfg!(target_os = "macos") && Path::new("/usr/bin/git").exists() {
        "/usr/bin/git"
    } else {
        "git"
    };
    let output = Command::new(program)
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

/// A site repo on `main` with a bare repo as its `origin`.
fn site_with_remote() -> (tempfile::TempDir, tempfile::TempDir) {
    let site = empty_site();
    let remote = tempfile::tempdir().unwrap();
    git(
        remote.path(),
        &["init", "--quiet", "--bare", "--initial-branch=main"],
    );
    let root = site.path();
    git(root, &["init", "--quiet", "--initial-branch=main"]);
    git(root, &["config", "user.name", "Test"]);
    git(root, &["config", "user.email", "test@example.com"]);
    fs::write(
        root.join(".gitignore"),
        "/images/\ncontent/**/*.jpg\ncontent/**/*.png\n",
    )
    .unwrap();
    fs::write(root.join("README.md"), "Test site\n").unwrap();
    git(root, &["add", "."]);
    git(root, &["commit", "--quiet", "-m", "Start"]);
    git(
        root,
        &["remote", "add", "origin", remote.path().to_str().unwrap()],
    );
    git(root, &["push", "--quiet", "origin", "main"]);
    (site, remote)
}

#[test]
fn publish_uploads_commits_and_pushes_content_but_not_drafts() {
    let r2 = FakeR2::start();
    let (site, remote) = site_with_remote();
    let root = site.path();
    add_post(root, "winter-light", false, &["small.png"]);
    add_post(root, "secret-draft", true, &["display-p3.jpg"]);

    let output = studio_with_env(root, &["publish"], &r2.env());
    assert_success(&output);

    // Only the published post's photo went up, signed, with the right headers.
    let manifest: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join("content/manifest.json")).unwrap())
            .unwrap();
    let hash = manifest["photos"]["posts/winter-light/small.png"]["hash"]
        .as_str()
        .unwrap();
    assert_eq!(
        r2.keys(),
        [
            format!("photos/{hash}/300.avif"),
            format!("photos/{hash}/300.jpg")
        ]
    );
    let objects = r2.objects.lock().unwrap().clone();
    let jpeg = &objects[&format!("photos/{hash}/300.jpg")];
    assert!(jpeg.signed);
    assert_eq!(jpeg.content_type, "image/jpeg");
    assert_eq!(jpeg.cache_control, "public, max-age=31536000, immutable");
    assert_eq!(
        jpeg.body,
        fs::read(root.join(format!("images/{hash}/300.jpg"))).unwrap()
    );
    assert_eq!(
        objects[&format!("photos/{hash}/300.avif")].content_type,
        "image/avif"
    );

    // The remote has the post and a manifest without the draft.
    let pushed = git(remote.path(), &["ls-tree", "-r", "--name-only", "main"]);
    assert_eq!(
        pushed.lines().collect::<Vec<_>>(),
        [
            ".gitignore",
            "README.md",
            "content/manifest.json",
            "content/posts/winter-light/index.md"
        ]
    );
    let pushed_manifest = git(remote.path(), &["show", "main:content/manifest.json"]);
    assert!(pushed_manifest.contains("winter-light") && !pushed_manifest.contains("secret-draft"));
    assert_eq!(
        git(remote.path(), &["log", "-1", "--format=%s", "main"]),
        "Publish content"
    );

    // The local manifest keeps the draft for previews.
    assert!(
        manifest["photos"]
            .get("posts/secret-draft/display-p3.jpg")
            .is_some()
    );

    // Publishing again uploads and commits nothing.
    let puts_before = r2.keys().len();
    let output = studio_with_env(root, &["publish"], &r2.env());
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Uploaded 0 new photos") && stdout.contains("No content changes"),
        "{stdout}"
    );
    assert_eq!(r2.keys().len(), puts_before);
    assert_eq!(git(remote.path(), &["rev-list", "--count", "main"]), "2");
}

#[test]
fn publish_refuses_to_push_code_changes() {
    let r2 = FakeR2::start();
    let (site, remote) = site_with_remote();
    let root = site.path();
    fs::write(root.join("README.md"), "Changed\n").unwrap();
    git(root, &["commit", "--quiet", "-am", "A code change"]);
    add_post(root, "winter-light", false, &["small.png"]);

    let output = studio_with_env(root, &["publish"], &r2.env());
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("outside content/"));
    assert_eq!(git(remote.path(), &["rev-list", "--count", "main"]), "1");
    // It stopped before uploading or committing anything.
    assert!(r2.keys().is_empty());
    assert_eq!(git(root, &["log", "-1", "--format=%s"]), "A code change");
}

#[test]
fn publish_needs_main_credentials_and_nothing_else_staged() {
    let r2 = FakeR2::start();
    let (site, _remote) = site_with_remote();
    let root = site.path();

    let output = studio_with_env(root, &["publish"], &[]);
    assert!(String::from_utf8_lossy(&output.stderr).contains("R2_ACCESS_KEY_ID"));

    fs::write(root.join("README.md"), "Staged\n").unwrap();
    git(root, &["add", "README.md"]);
    let output = studio_with_env(root, &["publish"], &r2.env());
    assert!(String::from_utf8_lossy(&output.stderr).contains("other changes are staged"));
    git(root, &["reset", "--quiet"]);

    git(root, &["switch", "--quiet", "-c", "feature"]);
    let output = studio_with_env(root, &["publish"], &r2.env());
    assert!(String::from_utf8_lossy(&output.stderr).contains("publish commits to main"));
    assert!(r2.keys().is_empty());
}

#[test]
fn publish_reads_settings_from_the_settings_file() {
    let r2 = FakeR2::start();
    let (site, _remote) = site_with_remote();
    let root = site.path();
    add_post(root, "winter-light", false, &["small.png"]);

    // Every setting in the file, and an empty variable that must not hide one.
    let lines: Vec<String> = r2.env().iter().map(|(k, v)| format!("{k}={v}")).collect();
    let file = settings_file(root);
    fs::write(&file, format!("# Test settings\n{}\n", lines.join("\n"))).unwrap();
    fs::set_permissions(&file, std::os::unix::fs::PermissionsExt::from_mode(0o600)).unwrap();
    let output = studio_with_env(root, &["publish"], &[("R2_BUCKET", "")]);
    assert_success(&output);
    assert!(!r2.keys().is_empty(), "nothing was uploaded");

    // A variable that is set wins over the file. This one points nowhere,
    // so a new photo cannot be uploaded.
    add_post(root, "spring", false, &["display-p3.jpg"]);
    let output = studio_with_env(root, &["publish"], &[("R2_ENDPOINT", "http://127.0.0.1:9")]);
    assert!(
        !output.status.success(),
        "an environment variable must override the file"
    );
}
