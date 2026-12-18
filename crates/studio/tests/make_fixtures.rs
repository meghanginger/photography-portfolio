//! Makes the fixture photos in `tests/fixtures/`. They are committed, so this
//! only needs to run again if a fixture must change:
//!
//!     cargo test -p studio --test make_fixtures -- --ignored

use std::fs;
use std::io::Cursor;
use std::path::PathBuf;

use exif::{Field, In, Rational, Tag, Value};
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::{ImageBuffer, ImageEncoder, Luma, Rgb, RgbImage};
use moxcms::ColorProfile;

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

#[test]
#[ignore = "run by hand to remake the fixtures"]
fn make_fixtures() {
    fs::create_dir_all(fixtures()).unwrap();
    rotated_with_gps();
    sixteen_bit_tiff();
    small_png();
    display_p3();
    grey_with_profile();
}

/// 640×400, red on the left and blue on the right, stored sideways:
/// EXIF orientation 6 says "turn 90° clockwise to view". It also has GPS.
fn rotated_with_gps() {
    let image = RgbImage::from_fn(640, 400, |x, _| {
        if x < 320 {
            Rgb([200, 30, 30])
        } else {
            Rgb([30, 30, 200])
        }
    });
    let fields = [
        Field {
            tag: Tag::Orientation,
            ifd_num: In::PRIMARY,
            value: Value::Short(vec![6]),
        },
        Field {
            tag: Tag::GPSLatitudeRef,
            ifd_num: In::PRIMARY,
            value: Value::Ascii(vec![b"N".to_vec()]),
        },
        Field {
            tag: Tag::GPSLatitude,
            ifd_num: In::PRIMARY,
            value: Value::Rational(vec![
                Rational::from((51, 1)),
                Rational::from((30, 1)),
                Rational::from((0, 1)),
            ]),
        },
        Field {
            tag: Tag::GPSLongitudeRef,
            ifd_num: In::PRIMARY,
            value: Value::Ascii(vec![b"W".to_vec()]),
        },
        Field {
            tag: Tag::GPSLongitude,
            ifd_num: In::PRIMARY,
            value: Value::Rational(vec![
                Rational::from((0, 1)),
                Rational::from((7, 1)),
                Rational::from((0, 1)),
            ]),
        },
    ];
    let mut writer = exif::experimental::Writer::new();
    for field in &fields {
        writer.push_field(field);
    }
    let mut tiff = Cursor::new(Vec::new());
    writer.write(&mut tiff, false).unwrap();

    let mut jpeg = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut jpeg, 90);
    encoder.set_exif_metadata(tiff.into_inner()).unwrap();
    encoder
        .write_image(image.as_raw(), 640, 400, image::ExtendedColorType::Rgb8)
        .unwrap();
    fs::write(fixtures().join("rotated-gps.jpg"), jpeg).unwrap();
}

/// 600×300, 16 bits per channel, a smooth gradient no 8-bit file could hold.
fn sixteen_bit_tiff() {
    let (width, height) = (600u32, 300u32);
    let mut data = Vec::with_capacity((width * height * 3) as usize);
    for _y in 0..height {
        for x in 0..width {
            let v = (x * 65535 / (width - 1)) as u16;
            data.extend_from_slice(&[v, v / 2, 65535 - v]);
        }
    }
    let mut out = Cursor::new(Vec::new());
    tiff::encoder::TiffEncoder::new(&mut out)
        .unwrap()
        .with_compression(tiff::encoder::Compression::Deflate(
            tiff::encoder::DeflateLevel::Best,
        ))
        .write_image::<tiff::encoder::colortype::RGB16>(width, height, &data)
        .unwrap();
    fs::write(fixtures().join("sixteen-bit.tif"), out.into_inner()).unwrap();
}

/// 300×200, smaller than every public size but one.
fn small_png() {
    let image = RgbImage::from_pixel(300, 200, Rgb([90, 120, 60]));
    image.save(fixtures().join("small.png")).unwrap();
}

/// A flat orange in Display P3, a wider gamut than sRGB.
fn display_p3() {
    let image = RgbImage::from_pixel(64, 64, Rgb([220, 120, 40]));
    let mut jpeg = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut jpeg, 95);
    encoder
        .set_icc_profile(ColorProfile::new_display_p3().encode().unwrap())
        .unwrap();
    encoder
        .write_image(image.as_raw(), 64, 64, image::ExtendedColorType::Rgb8)
        .unwrap();
    fs::write(fixtures().join("display-p3.jpg"), jpeg).unwrap();
}

/// A 16-bit greyscale scan with a grey gamma 2.2 profile, as black and white
/// scanning software often writes.
fn grey_with_profile() {
    let image: ImageBuffer<Luma<u16>, Vec<u16>> =
        ImageBuffer::from_fn(200, 100, |x, _| Luma([(x * 300) as u16]));
    let bytes: Vec<u8> = image
        .as_raw()
        .iter()
        .flat_map(|v| v.to_be_bytes())
        .collect();
    let mut png = Vec::new();
    let mut encoder = PngEncoder::new(&mut png);
    encoder
        .set_icc_profile(ColorProfile::new_gray_with_gamma(2.2).encode().unwrap())
        .unwrap();
    encoder
        .write_image(&bytes, 200, 100, image::ExtendedColorType::L16)
        .unwrap();
    fs::write(fixtures().join("grey-gamma-22.png"), png).unwrap();
}
