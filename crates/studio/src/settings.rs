//! Every number that changes what the published images look like.
//!
//! AVIF quality 85 was chosen by comparing real colour film scans at 2400
//! pixels: 75 and 80 smoothed the grain on plain areas, 85 kept it. Black and
//! white scans have not been compared yet.
//! Changing anything here changes every photo's hash, so the next build
//! remakes every image and the next publish uploads them again.

/// Public sizes, in pixels on the long edge. The site's widest photos show
/// 1200 CSS pixels wide, and Retina screens draw 2 pixels for each, so the
/// largest size is 2400. Browsers pick the smallest size that fills the space,
/// so phones and ordinary screens still download the smaller files.
pub const SIZES: [u32; 6] = [480, 800, 1200, 1600, 2000, 2400];

/// ravif quality, 1 to 100.
pub const AVIF_QUALITY: f32 = 85.0;

/// ravif speed, 1 (slowest, smallest files) to 10 (fastest).
/// Slower encoding makes smaller files at the same quality, and only costs
/// time on the owner's laptop.
pub const AVIF_SPEED: u8 = 4;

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
