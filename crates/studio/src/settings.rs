//! Every number that changes what the published images look like.
//!
//! The quality values are placeholders until the owner chooses them by
//! comparing real scans, black and white and colour.
//! Changing anything here changes every photo's hash, so the next build
//! remakes every image and the next publish uploads them again.

/// Public sizes, in pixels on the long edge. 1600 is the largest public size.
pub const SIZES: [u32; 4] = [480, 800, 1200, 1600];

/// ravif quality, 1 to 100.
pub const AVIF_QUALITY: f32 = 80.0;

/// ravif speed, 1 (slowest, smallest files) to 10 (fastest).
pub const AVIF_SPEED: u8 = 6;

/// JPEG quality, 1 to 100. Colour is not subsampled (4:4:4), to keep grain.
pub const JPEG_QUALITY: u8 = 88;

/// Raise this when the image code changes in a way that changes its output.
pub const PIPELINE_VERSION: u32 = 1;

/// Where `build` writes images, relative to the repo root. Git ignores it.
/// The layout matches R2: `<hash>/<size>.<avif|jpg>`.
pub const OUTPUT_DIR: &str = "images";

/// Image file types `build` reads.
pub const PHOTO_EXTENSIONS: [&str; 5] = ["jpg", "jpeg", "png", "tif", "tiff"];

/// Text that goes into every photo's hash along with the photo itself.
pub fn fingerprint() -> String {
    format!(
        "studio pipeline {PIPELINE_VERSION}; sizes {SIZES:?}; avif {AVIF_QUALITY} {AVIF_SPEED}; jpeg {JPEG_QUALITY}"
    )
}
