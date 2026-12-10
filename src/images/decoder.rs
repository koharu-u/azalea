use std::io::Cursor;

use image::{DynamicImage, ImageDecoder as _, ImageFormat, ImageReader, Limits};

use super::LoadError;

mod webp;

pub(super) const MAX_SIDE: u32 = 8192;
pub(super) const MAX_PIXELS: u64 = 32 * 1024 * 1024;
const MAX_DECODE_BYTES: u64 = 256 * 1024 * 1024;

pub(super) fn decode(bytes: &[u8]) -> Result<DynamicImage, LoadError> {
    let format = image::guess_format(bytes).map_err(|_| LoadError::UnsupportedFormat)?;
    if !matches!(
        format,
        ImageFormat::Jpeg
            | ImageFormat::Png
            | ImageFormat::WebP
            | ImageFormat::Gif
            | ImageFormat::Bmp
            | ImageFormat::Tiff
    ) {
        return Err(LoadError::UnsupportedFormat);
    }
    if format == ImageFormat::WebP {
        webp::validate_frame(bytes)?;
    }

    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(MAX_DECODE_BYTES);
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    reader.limits(limits.clone());
    let mut decoder = reader.into_decoder()?;
    let (width, height) = decoder.dimensions();
    validate_dimensions(width, height)?;
    limits.reserve(decoder.total_bytes())?;
    decoder.set_limits(limits)?;

    // The still-image interfaces read the first GIF frame and first TIFF page.
    Ok(DynamicImage::from_decoder(decoder)?)
}

pub(super) fn validate_dimensions(width: u32, height: u32) -> Result<(), LoadError> {
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE {
        return Err(LoadError::InvalidDimensions);
    }

    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(LoadError::ResourceLimit);
    }

    Ok(())
}
