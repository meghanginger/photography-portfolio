//! Turns one original photo into the public AVIF and JPEG files.
//!
//! The steps, in order:
//! 1. Decode, keeping the colour profile and the EXIF rotation.
//! 2. Rotate the pixels to match the EXIF rotation.
//! 3. Convert the pixels to sRGB, at 16 bits per channel.
//! 4. For each public size, shrink and encode. Encoders write only pixels and
//!    the sRGB profile, so EXIF, GPS and all other metadata are left behind.

use std::io::Cursor;
use std::sync::LazyLock;

use anyhow::{Context, Result, bail};
use fast_image_resize::{FilterType, ResizeAlg, ResizeOptions, Resizer};
use image::{DynamicImage, ImageDecoder, ImageReader, Rgb, Rgba};
use moxcms::{ColorProfile, DataColorSpace, Layout, TransformOptions};
use sha2::{Digest, Sha256};

use crate::settings::{AVIF_QUALITY, AVIF_SPEED, JPEG_QUALITY, SIZES, fingerprint};

/// 16-bit RGB pixels, already in sRGB.
type Rgb16Image = image::ImageBuffer<Rgb<u16>, Vec<u16>>;

/// The sRGB profile embedded in every JPEG.
static SRGB_ICC: LazyLock<Vec<u8>> = LazyLock::new(|| {
    ColorProfile::new_srgb()
        .encode()
        .expect("the built-in sRGB profile encodes")
});

/// First 8 hex characters of SHA-256 over the settings and the original's bytes.
/// The same photo with the same settings always gets the same hash.
pub fn photo_hash(original: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(fingerprint().as_bytes());
    hasher.update([0]);
    hasher.update(original);
    let digest = hasher.finalize();
    digest[..4]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The public sizes for a photo whose long edge is `long_edge` pixels.
/// Sizes larger than the photo are left out, and the photo's own size is
/// added if it falls between them, so nothing is enlarged and no detail lost.
pub fn sizes_for(long_edge: u32) -> Vec<u32> {
    let mut sizes: Vec<u32> = SIZES.iter().copied().filter(|&s| s <= long_edge).collect();
    let largest = *SIZES.last().unwrap();
    if long_edge < largest && !sizes.contains(&long_edge) {
        sizes.push(long_edge);
    }
    sizes
}

/// One public size of a photo.
pub struct Rendition {
    pub size: u32,
    pub avif: Vec<u8>,
    pub jpeg: Vec<u8>,
}

/// Everything made from one original.
pub struct Processed {
    /// Width and height of the largest public size.
    pub width: u32,
    pub height: u32,
    /// Average colour, as `#rrggbb`.
    pub colour: String,
    pub renditions: Vec<Rendition>,
}

pub fn process(original: &[u8]) -> Result<Processed> {
    let image = decode_upright_srgb(original)?;
    let long_edge = image.width().max(image.height());
    let sizes = sizes_for(long_edge);

    let mut renditions = Vec::new();
    let mut smallest: Option<(Vec<u8>, u32, u32)> = None;
    let mut largest_dimensions = (0, 0);
    for &size in &sizes {
        let (width, height) = fit(image.width(), image.height(), size);
        let rgb8 = to_8_bit(&shrink(&image, width, height)?);
        renditions.push(Rendition {
            size,
            avif: encode_avif(&rgb8, width, height)?,
            jpeg: encode_jpeg(&rgb8, width, height)?,
        });
        if smallest.is_none() {
            smallest = Some((rgb8, width, height));
        }
        largest_dimensions = (width, height);
    }

    let (pixels, _, _) = smallest.expect("every photo has at least one size");
    Ok(Processed {
        width: largest_dimensions.0,
        height: largest_dimensions.1,
        colour: average_colour(&pixels),
        renditions,
    })
}

/// Steps 1 to 3: decode, rotate upright and convert to 16-bit sRGB.
fn decode_upright_srgb(original: &[u8]) -> Result<Rgb16Image> {
    let mut reader = ImageReader::new(Cursor::new(original))
        .with_guessed_format()
        .context("reading the file")?;
    // Large 16-bit scans pass image's default 512 MiB memory limit.
    reader.no_limits();
    let mut decoder = reader
        .into_decoder()
        .context("not a JPEG, PNG or TIFF that studio can read")?;
    let icc = decoder
        .icc_profile()
        .context("reading the colour profile")?;
    let orientation = decoder.orientation().context("reading the EXIF rotation")?;
    let mut image = DynamicImage::from_decoder(decoder).context("decoding the photo")?;
    image.apply_orientation(orientation);
    to_srgb(image, icc.as_deref())
}

/// Converts pixels to sRGB using the photo's embedded profile. A photo
/// without a profile is assumed to be sRGB already, as browsers assume.
/// Transparent areas are placed on white, because JPEG has no transparency.
fn to_srgb(image: DynamicImage, icc: Option<&[u8]>) -> Result<Rgb16Image> {
    let has_alpha = image.color().has_alpha();
    let is_grey = !image.color().has_color();
    let (width, height) = (image.width(), image.height());

    let profile = match icc {
        Some(bytes) => Some(
            ColorProfile::new_from_slice(bytes)
                .context("the embedded colour profile is damaged")?,
        ),
        None => None,
    };

    // Pixels in the layout the profile describes, and the layout's name.
    let (source, layout): (Vec<u16>, Layout) = match &profile {
        None => (image.to_rgba16().into_raw(), Layout::Rgba),
        Some(p) if p.color_space == DataColorSpace::Gray && is_grey => {
            if has_alpha {
                (image.to_luma_alpha16().into_raw(), Layout::GrayAlpha)
            } else {
                (image.to_luma16().into_raw(), Layout::Gray)
            }
        }
        Some(p) if p.color_space == DataColorSpace::Rgb => {
            if has_alpha {
                (image.to_rgba16().into_raw(), Layout::Rgba)
            } else {
                (image.to_rgb16().into_raw(), Layout::Rgb)
            }
        }
        Some(p) => bail!(
            "the photo's colour profile is for {:?} but the pixels are {}; export it as RGB or greyscale",
            p.color_space,
            if is_grey { "greyscale" } else { "colour" }
        ),
    };

    let pixel_count = (width * height) as usize;
    let rgba: Vec<u16> = match &profile {
        None => source,
        Some(profile) => {
            let transform = profile
                .create_transform_16bit(
                    layout,
                    &ColorProfile::new_srgb(),
                    Layout::Rgba,
                    TransformOptions::default(),
                )
                .context("converting the colour profile to sRGB")?;
            let mut out = vec![0u16; pixel_count * 4];
            transform
                .transform(&source, &mut out)
                .context("converting the photo to sRGB")?;
            if !has_alpha {
                // Some transforms leave alpha untouched when the source has none.
                out.as_chunks_mut::<4>()
                    .0
                    .iter_mut()
                    .for_each(|px| px[3] = u16::MAX);
            }
            out
        }
    };

    let mut rgb = Rgb16Image::new(width, height);
    for (pixel, src) in rgb.pixels_mut().zip(rgba.as_chunks::<4>().0) {
        *pixel = flatten_on_white(Rgba(*src));
    }
    Ok(rgb)
}

fn flatten_on_white(px: Rgba<u16>) -> Rgb<u16> {
    let alpha = px[3] as u32;
    let mix = |c: u16| {
        ((c as u32 * alpha + u16::MAX as u32 * (u16::MAX as u32 - alpha)) / u16::MAX as u32) as u16
    };
    Rgb([mix(px[0]), mix(px[1]), mix(px[2])])
}

/// Dimensions with `long_edge` on the longer side, keeping the shape.
fn fit(width: u32, height: u32, long_edge: u32) -> (u32, u32) {
    let scale = |short: u32, long: u32| {
        ((short as f64 * long_edge as f64 / long as f64).round() as u32).max(1)
    };
    if width >= height {
        (long_edge, scale(height, width))
    } else {
        (scale(width, height), long_edge)
    }
}

fn shrink(image: &Rgb16Image, width: u32, height: u32) -> Result<Rgb16Image> {
    if (width, height) == image.dimensions() {
        return Ok(image.clone());
    }
    let mut out = Rgb16Image::new(width, height);
    let options = ResizeOptions::new().resize_alg(ResizeAlg::Convolution(FilterType::Lanczos3));
    Resizer::new()
        .resize(image, &mut out, &options)
        .context("resizing")?;
    Ok(out)
}

fn to_8_bit(image: &Rgb16Image) -> Vec<u8> {
    image
        .as_raw()
        .iter()
        .map(|&v| ((v as u32 * 255 + 32767) / 65535) as u8)
        .collect()
}

fn encode_avif(rgb8: &[u8], width: u32, height: u32) -> Result<Vec<u8>> {
    let pixels: Vec<ravif::RGB8> = rgb8
        .as_chunks::<3>()
        .0
        .iter()
        .map(|&[r, g, b]| ravif::RGB8::new(r, g, b))
        .collect();
    let encoded = ravif::Encoder::new()
        .with_quality(AVIF_QUALITY)
        .with_speed(AVIF_SPEED)
        .encode_rgb(ravif::Img::new(
            &pixels[..],
            width as usize,
            height as usize,
        ))
        .context("encoding AVIF")?;
    // ravif marks the file as sRGB with the standard AVIF colour fields
    // (BT.709 primaries, sRGB transfer), which is how AVIF names sRGB.
    Ok(encoded.avif_file)
}

fn encode_jpeg(rgb8: &[u8], width: u32, height: u32) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut encoder = jpeg_encoder::Encoder::new(&mut out, JPEG_QUALITY);
    encoder.set_sampling_factor(jpeg_encoder::SamplingFactor::R_4_4_4);
    encoder.set_progressive(true);
    encoder.set_optimized_huffman_tables(true);
    encoder
        .add_icc_profile(&SRGB_ICC)
        .context("embedding the sRGB profile")?;
    encoder
        .encode(
            rgb8,
            width as u16,
            height as u16,
            jpeg_encoder::ColorType::Rgb,
        )
        .context("encoding JPEG")?;
    Ok(out)
}

fn average_colour(rgb8: &[u8]) -> String {
    let mut sums = [0u64; 3];
    for px in rgb8.as_chunks::<3>().0 {
        for (sum, &v) in sums.iter_mut().zip(px) {
            *sum += v as u64;
        }
    }
    let count = (rgb8.len() / 3).max(1) as u64;
    let [r, g, b] = sums.map(|s| (s + count / 2) / count);
    format!("#{r:02x}{g:02x}{b:02x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_enlarges() {
        assert_eq!(sizes_for(6000), [480, 800, 1200, 1600, 2000, 2400]);
        assert_eq!(sizes_for(2400), [480, 800, 1200, 1600, 2000, 2400]);
        assert_eq!(sizes_for(1600), [480, 800, 1200, 1600]);
        assert_eq!(sizes_for(1200), [480, 800, 1200]);
        assert_eq!(sizes_for(1000), [480, 800, 1000]);
        assert_eq!(sizes_for(300), [300]);
    }

    #[test]
    fn keeps_the_shape() {
        assert_eq!(fit(6000, 4000, 1600), (1600, 1067));
        assert_eq!(fit(4000, 6000, 480), (320, 480));
        assert_eq!(fit(5000, 1, 480), (480, 1));
    }

    #[test]
    fn hash_is_8_hex_characters_and_stable() {
        let hash = photo_hash(b"photo");
        assert_eq!(hash.len(), 8);
        assert_eq!(hash, photo_hash(b"photo"));
        assert_ne!(hash, photo_hash(b"other photo"));
    }

    #[test]
    fn average_of_two_pixels() {
        assert_eq!(average_colour(&[0, 0, 0, 255, 255, 255]), "#808080");
    }
}
