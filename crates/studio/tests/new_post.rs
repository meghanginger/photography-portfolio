mod common;

use std::fs;

use common::{empty_site, studio, studio_ok};

#[test]
fn new_makes_a_draft_with_every_required_field() {
    let site = empty_site();
    studio_ok(site.path(), &["new", "winter-light"]);
    let text = fs::read_to_string(site.path().join("content/posts/winter-light/index.md")).unwrap();

    assert!(
        text.starts_with("---\ntitle: Winter light\ndate: 20"),
        "{text}"
    );
    for field in ["summary: ", "cover: 01.jpg", "draft: true"] {
        assert!(text.contains(field), "missing {field} in\n{text}");
    }
    assert!(
        text.contains("](01.jpg"),
        "the template shows how to place a photo"
    );
}

#[test]
fn new_refuses_an_existing_post_or_a_bad_slug() {
    let site = empty_site();
    studio_ok(site.path(), &["new", "winter-light"]);
    assert!(
        !studio(site.path(), &["new", "winter-light"])
            .status
            .success()
    );
    assert!(
        !studio(site.path(), &["new", "Winter Light"])
            .status
            .success()
    );
    assert!(!studio(site.path(), &["new", "../outside"]).status.success());
}
