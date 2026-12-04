//! Resizing product photos for the web: a small copy for cards and thumbnails, and a large one for
//! the product page and zoom. Copies are JPEG, which every browser shows and the `image` crate
//! encodes well (its WebP encoder is lossless only, so it makes bigger files for photos).

use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageError, ImageReader, Limits, Rgb, RgbImage};

/// The longest side of the small copy: sharp in a shop card on a high-density screen.
pub const SMALL: u32 = 800;
/// The longest side of the large copy: the product page and full-screen zoom.
pub const LARGE: u32 = 1600;
/// JPEG quality: the usual balance between size and visible artefacts.
const QUALITY: u8 = 82;
/// Uploads are at most 4 MB, but a small file can still claim enormous dimensions.
const MAX_SIDE: u32 = 12_000;

/// The two copies of a photo, as JPEG bytes.
pub struct PhotoSizes {
    pub small: Vec<u8>,
    pub large: Vec<u8>,
}

/// Makes the small and large copies of an uploaded image (JPEG, PNG, GIF, BMP or WebP).
///
/// Phone photos are turned upright using their EXIF orientation. Re-encoding drops the original's
/// metadata, such as the GPS location a phone may have recorded. Images are never enlarged.
pub fn photo_sizes(bytes: &[u8]) -> Result<PhotoSizes, ImageError> {
    let image = decode(bytes)?;
    Ok(PhotoSizes {
        small: jpeg(&fit(&image, SMALL))?,
        large: jpeg(&fit(&image, LARGE))?,
    })
}

fn decode(bytes: &[u8]) -> Result<DynamicImage, ImageError> {
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);

    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    reader.limits(limits);
    let mut decoder = reader.into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    Ok(image)
}

/// Scales the image down so its longest side is at most `max`, keeping its shape.
fn fit(image: &DynamicImage, max: u32) -> DynamicImage {
    if image.width() <= max && image.height() <= max {
        image.clone()
    } else {
        image.resize(max, max, FilterType::Lanczos3)
    }
}

/// JPEG has no transparency, so transparent parts become white rather than black.
fn jpeg(image: &DynamicImage) -> Result<Vec<u8>, ImageError> {
    let rgb = if image.color().has_alpha() {
        on_white(image)
    } else {
        image.to_rgb8()
    };

    let mut bytes = Vec::new();
    JpegEncoder::new_with_quality(&mut bytes, QUALITY).encode_image(&rgb)?;
    Ok(bytes)
}

fn on_white(image: &DynamicImage) -> RgbImage {
    let rgba = image.to_rgba8();
    RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let [r, g, b, a] = rgba.get_pixel(x, y).0;
        let blend = |channel: u8| {
            let alpha = u16::from(a);
            let value = (u16::from(channel) * alpha + 255 * (255 - alpha)) / 255;
            u8::try_from(value).unwrap_or(u8::MAX)
        };
        Rgb([blend(r), blend(g), blend(b)])
    })
}

#[cfg(test)]
mod tests {
    use image::{ImageFormat, Rgba, RgbaImage};

    use super::*;

    fn png(width: u32, height: u32, pixel: Rgba<u8>) -> Vec<u8> {
        let mut bytes = Vec::new();
        RgbaImage::from_pixel(width, height, pixel)
            .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
            .expect("the PNG encodes");
        bytes
    }

    fn dimensions(jpeg: &[u8]) -> (u32, u32) {
        let image = image::load_from_memory_with_format(jpeg, ImageFormat::Jpeg).expect("a JPEG");
        (image.width(), image.height())
    }

    #[test]
    fn large_photos_are_scaled_down_keeping_their_shape() {
        let sizes = photo_sizes(&png(3200, 2400, Rgba([10, 20, 30, 255]))).unwrap();

        assert_eq!(dimensions(&sizes.small), (800, 600));
        assert_eq!(dimensions(&sizes.large), (1600, 1200));
    }

    #[test]
    fn tall_photos_fit_by_their_height() {
        let sizes = photo_sizes(&png(1000, 2000, Rgba([10, 20, 30, 255]))).unwrap();

        assert_eq!(dimensions(&sizes.small), (400, 800));
        assert_eq!(dimensions(&sizes.large), (800, 1600));
    }

    #[test]
    fn small_photos_are_never_enlarged() {
        let sizes = photo_sizes(&png(640, 480, Rgba([10, 20, 30, 255]))).unwrap();

        assert_eq!(dimensions(&sizes.small), (640, 480));
        assert_eq!(dimensions(&sizes.large), (640, 480));
    }

    #[test]
    fn transparency_becomes_white() {
        let sizes = photo_sizes(&png(10, 10, Rgba([0, 0, 0, 0]))).unwrap();

        let image = image::load_from_memory(&sizes.small).unwrap().to_rgb8();
        assert!(image.get_pixel(5, 5).0.iter().all(|channel| *channel > 245));
    }

    #[test]
    fn files_that_are_not_images_are_refused() {
        assert!(photo_sizes(b"%PDF-1.7 not an image").is_err());
    }
}
