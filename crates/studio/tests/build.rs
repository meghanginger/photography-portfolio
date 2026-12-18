//! `studio build` on the fixture photos. The rules are in SPEC.md section 4.
mod common;

use std::fs;
use std::time::SystemTime;

use common::{
    add_post, avif_dimensions, empty_site, fixture, manifest, output_image, output_path, studio_ok,
};
use image::{GenericImageView, ImageDecoder};
use serde_json::json;

#[test]
fn exif_rotation_is_applied() {
    let site = empty_site();
    add_post(site.path(), "trip", false, &["rotated-gps.jpg"]);
    studio_ok(site.path(), &["build"]);

    // Stored as 640×400 landscape with "turn 90° clockwise", so it shows as 400×640.
    let entry = &manifest(site.path())["photos"]["posts/trip/rotated-gps.jpg"];
    assert_eq!(
        (&entry["width"], &entry["height"]),
        (&json!(400), &json!(640))
    );
    assert_eq!(entry["sizes"], json!([480, 640]));

    let image = output_image(site.path(), entry, 640, "jpg");
    assert_eq!(image.dimensions(), (400, 640));
    // Turning clockwise puts the red left half at the top.
    let top = image.get_pixel(200, 100);
    let bottom = image.get_pixel(200, 540);
    assert!(
        top[0] > 150 && top[2] < 80,
        "top should be red, got {top:?}"
    );
    assert!(
        bottom[2] > 150 && bottom[0] < 80,
        "bottom should be blue, got {bottom:?}"
    );

    // The AVIF is made from the same upright pixels.
    for (size, dimensions) in [(640, (400, 640)), (480, (300, 480))] {
        let avif = fs::read(output_path(site.path(), entry, size, "avif")).unwrap();
        assert_eq!(avif_dimensions(&avif), dimensions);
    }
}

#[test]
fn gps_and_other_metadata_are_removed() {
    // The fixture really does carry GPS.
    let original = fs::read(fixture("rotated-gps.jpg")).unwrap();
    let exif = exif::Reader::new()
        .read_from_container(&mut std::io::Cursor::new(&original))
        .unwrap();
    assert!(
        exif.get_field(exif::Tag::GPSLatitude, exif::In::PRIMARY)
            .is_some()
    );

    let site = empty_site();
    add_post(site.path(), "trip", false, &["rotated-gps.jpg"]);
    studio_ok(site.path(), &["build"]);
    let entry = &manifest(site.path())["photos"]["posts/trip/rotated-gps.jpg"];

    for size in [480, 640] {
        for ext in ["jpg", "avif"] {
            let bytes = fs::read(output_path(site.path(), entry, size, ext)).unwrap();
            assert!(!contains(&bytes, b"Exif"), "{size}.{ext} has an EXIF block");
            assert!(!contains(&bytes, b"GPS"), "{size}.{ext} mentions GPS");
            let found = exif::Reader::new().read_from_container(&mut std::io::Cursor::new(&bytes));
            assert!(found.is_err(), "{size}.{ext} has readable EXIF");
        }
        // The only extra block in the JPEG is the sRGB profile.
        let bytes = fs::read(output_path(site.path(), entry, size, "jpg")).unwrap();
        let app_blocks: Vec<u8> = jpeg_segments(&bytes)
            .into_iter()
            .filter(|m| (0xe1..=0xef).contains(m))
            .collect();
        assert_eq!(
            app_blocks,
            [0xe2],
            "{size}.jpg should only have the ICC block (APP2)"
        );
    }
}

#[test]
fn sixteen_bit_tiff_is_read() {
    let site = empty_site();
    add_post(site.path(), "scans", false, &["sixteen-bit.tif"]);
    studio_ok(site.path(), &["build"]);

    let entry = &manifest(site.path())["photos"]["posts/scans/sixteen-bit.tif"];
    assert_eq!(entry["sizes"], json!([480, 600]));
    assert_eq!(
        (&entry["width"], &entry["height"]),
        (&json!(600), &json!(300))
    );

    // The gradient runs from blue on the left to orange on the right.
    let image = output_image(site.path(), entry, 600, "jpg");
    let left = image.get_pixel(5, 150);
    let right = image.get_pixel(594, 150);
    assert!(
        left[2] > 240 && left[0] < 15,
        "left should be blue, got {left:?}"
    );
    assert!(
        right[0] > 240 && right[2] < 15,
        "right should be orange, got {right:?}"
    );
}

#[test]
fn small_photos_are_never_enlarged() {
    let site = empty_site();
    add_post(site.path(), "small", false, &["small.png"]);
    studio_ok(site.path(), &["build"]);

    let entry = &manifest(site.path())["photos"]["posts/small/small.png"];
    assert_eq!(entry["sizes"], json!([300]));
    assert_eq!(
        (&entry["width"], &entry["height"]),
        (&json!(300), &json!(200))
    );
    assert_eq!(
        output_image(site.path(), entry, 300, "jpg").dimensions(),
        (300, 200)
    );
    assert_eq!(
        avif_dimensions(&fs::read(output_path(site.path(), entry, 300, "avif")).unwrap()),
        (300, 200)
    );
    assert!(!output_path(site.path(), entry, 480, "jpg").exists());
    assert_eq!(entry["colour"], json!("#5a783c"));
}

#[test]
fn colours_are_converted_to_srgb_and_the_profile_embedded() {
    let site = empty_site();
    add_post(
        site.path(),
        "colour",
        false,
        &["display-p3.jpg", "grey-gamma-22.png"],
    );
    studio_ok(site.path(), &["build"]);
    let photos = &manifest(site.path())["photos"];

    // Display P3 orange (220, 120, 40) is a more saturated orange in sRGB.
    let p3 = output_image(
        site.path(),
        &photos["posts/colour/display-p3.jpg"],
        64,
        "jpg",
    );
    let px = p3.get_pixel(32, 32);
    assert!(
        px[0] >= 235 && px[1] >= 105 && px[1] <= 125 && px[2] <= 20,
        "got {px:?}"
    );

    // Every JPEG carries an sRGB profile.
    let path = output_path(
        site.path(),
        &photos["posts/colour/display-p3.jpg"],
        64,
        "jpg",
    );
    let mut decoder = image::codecs::jpeg::JpegDecoder::new(std::io::BufReader::new(
        fs::File::open(path).unwrap(),
    ))
    .unwrap();
    let icc = decoder.icc_profile().unwrap().expect("an embedded profile");
    let profile = moxcms::ColorProfile::new_from_slice(&icc).unwrap();
    let srgb = moxcms::ColorProfile::new_srgb();
    assert_eq!(profile.red_colorant, srgb.red_colorant);
    assert_eq!(profile.blue_colorant, srgb.blue_colorant);

    // ravif names sRGB in the AV1 stream's own colour fields (BT.709
    // primaries, sRGB transfer). It writes a separate `colr` box only for
    // other colour spaces, so an AVIF with any `colr` box is not sRGB.
    let avif = fs::read(output_path(
        site.path(),
        &photos["posts/colour/display-p3.jpg"],
        64,
        "avif",
    ))
    .unwrap();
    assert!(
        !contains(&avif, b"colr"),
        "the AVIF should not name another colour space"
    );

    // A greyscale scan with a grey profile stays neutral.
    let grey = output_image(
        site.path(),
        &photos["posts/colour/grey-gamma-22.png"],
        200,
        "jpg",
    );
    let px = grey.get_pixel(150, 50);
    assert!(
        px[0].abs_diff(px[1]) <= 2 && px[1].abs_diff(px[2]) <= 2,
        "grey should stay grey, got {px:?}"
    );
}

#[test]
fn a_second_run_does_no_work_and_leaves_the_manifest_identical() {
    let site = empty_site();
    add_post(
        site.path(),
        "trip",
        false,
        &["rotated-gps.jpg", "small.png"],
    );
    let first = studio_ok(site.path(), &["build"]);
    assert!(first.contains("2 processed"), "{first}");

    let manifest_before = fs::read(site.path().join("content/manifest.json")).unwrap();
    let times_before = modified_times(site.path());

    let second = studio_ok(site.path(), &["build"]);
    assert!(
        second.contains("0 processed, 2 unchanged. Manifest unchanged."),
        "{second}"
    );
    assert_eq!(
        fs::read(site.path().join("content/manifest.json")).unwrap(),
        manifest_before
    );
    assert_eq!(
        modified_times(site.path()),
        times_before,
        "no file was rewritten"
    );
}

#[test]
fn changed_and_deleted_photos_are_noticed() {
    let site = empty_site();
    add_post(site.path(), "trip", false, &["small.png", "display-p3.jpg"]);
    studio_ok(site.path(), &["build"]);
    let old_hash = manifest(site.path())["photos"]["posts/trip/small.png"]["hash"].clone();

    // Replace one photo's contents, and delete the other along with its link.
    let folder = site.path().join("content/posts/trip");
    fs::write(
        folder.join("small.png"),
        fs::read(fixture("grey-gamma-22.png")).unwrap(),
    )
    .unwrap();
    fs::remove_file(folder.join("display-p3.jpg")).unwrap();
    let text = fs::read_to_string(folder.join("index.md"))
        .unwrap()
        .replace("![A test photo](display-p3.jpg)", "");
    fs::write(folder.join("index.md"), text).unwrap();

    let out = studio_ok(site.path(), &["build"]);
    assert!(out.contains("1 processed"), "{out}");
    let photos = manifest(site.path())["photos"].clone();
    assert_ne!(photos["posts/trip/small.png"]["hash"], old_hash);
    assert!(photos.get("posts/trip/display-p3.jpg").is_none());
}

#[test]
fn entries_are_kept_when_originals_are_missing_but_still_used() {
    // A fresh clone has the manifest and the text but no originals.
    let site = empty_site();
    add_post(site.path(), "trip", false, &["small.png"]);
    studio_ok(site.path(), &["build"]);
    let before = manifest(site.path());

    fs::remove_file(site.path().join("content/posts/trip/small.png")).unwrap();
    let out = studio_ok(site.path(), &["build"]);
    assert!(out.contains("Kept posts/trip/small.png"), "{out}");
    assert_eq!(manifest(site.path()), before);
}

#[test]
fn portfolio_photos_are_built() {
    let site = empty_site();
    let portfolio = site.path().join("content/portfolio");
    fs::create_dir_all(&portfolio).unwrap();
    fs::copy(fixture("small.png"), portfolio.join("small.png")).unwrap();
    fs::write(
        portfolio.join("portfolio.yaml"),
        "- file: small.png\n  alt: A green field\n",
    )
    .unwrap();
    studio_ok(site.path(), &["build"]);
    assert_eq!(
        manifest(site.path())["photos"]["portfolio/small.png"]["sizes"],
        json!([300])
    );
}

#[test]
fn about_page_photos_are_built_and_kept_while_used() {
    let site = empty_site();
    let about = site.path().join("content/about");
    fs::create_dir_all(&about).unwrap();
    fs::copy(fixture("small.png"), about.join("me.png")).unwrap();
    fs::write(
        about.join("index.md"),
        "---\ntitle: About\ndescription: About.\n---\n\n![Me at work](me.png)\n",
    )
    .unwrap();
    studio_ok(site.path(), &["build"]);
    assert_eq!(
        manifest(site.path())["photos"]["about/me.png"]["sizes"],
        json!([300])
    );

    // Still used, so kept even when the original is not on this computer.
    fs::remove_file(about.join("me.png")).unwrap();
    studio_ok(site.path(), &["build"]);
    assert!(manifest(site.path())["photos"]["about/me.png"].is_object());
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

/// The marker byte of each JPEG segment before the image data.
fn jpeg_segments(bytes: &[u8]) -> Vec<u8> {
    let mut markers = Vec::new();
    let mut i = 2;
    while i + 4 <= bytes.len() && bytes[i] == 0xff {
        let marker = bytes[i + 1];
        markers.push(marker);
        if marker == 0xda {
            break;
        }
        i += 2 + u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]) as usize;
    }
    markers
}

fn modified_times(root: &std::path::Path) -> Vec<(std::path::PathBuf, SystemTime)> {
    let mut times = Vec::new();
    let mut stack = vec![root.join("images")];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                times.push((
                    path.clone(),
                    fs::metadata(&path).unwrap().modified().unwrap(),
                ));
            }
        }
    }
    times.sort();
    times
}
