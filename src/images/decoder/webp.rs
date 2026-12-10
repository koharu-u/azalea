use image::error::DecodingError;
use image::{ImageError, ImageFormat};

use super::{LoadError, validate_dimensions};

/// Lossy WebP allocates its decode buffers using the embedded VP8 dimensions before comparing
/// them with the container dimensions. Check the selected frame's header before invoking it.
/// Container layout: https://developers.google.com/speed/webp/docs/riff_container
pub(super) fn validate_frame(bytes: &[u8]) -> Result<(), LoadError> {
    let mut chunks = bytes.get(12..).ok_or_else(malformed)?;
    let Some((kind, payload)) = next_chunk(&mut chunks)? else {
        return Err(malformed());
    };
    match kind {
        b"VP8 " => validate_vp8(payload, None),
        b"VP8X" => {
            let (canvas_width, canvas_height) = extended_dimensions(payload, 4)?;
            validate_dimensions(canvas_width, canvas_height)?;
            let animated = payload[0] & 0x02 != 0;
            while let Some((kind, payload)) = next_chunk(&mut chunks)? {
                match (animated, kind) {
                    (true, b"ANMF") => return validate_animation_frame(payload),
                    (false, b"VP8 ") => {
                        return validate_vp8(payload, Some((canvas_width, canvas_height)));
                    }
                    (false, b"VP8L") => return Ok(()),
                    _ => {}
                }
            }
            Err(malformed())
        }
        // The codec validates other headers, including VP8L dimensions before allocation.
        _ => Ok(()),
    }
}

fn validate_animation_frame(payload: &[u8]) -> Result<(), LoadError> {
    let expected_size = extended_dimensions(payload, 6)?;
    validate_dimensions(expected_size.0, expected_size.1)?;
    let mut chunks = payload.get(16..).ok_or_else(malformed)?;
    match next_chunk(&mut chunks)? {
        Some((b"VP8 ", vp8)) => validate_vp8(vp8, Some(expected_size)),
        Some((b"VP8L", _)) => Ok(()),
        Some((b"ALPH", _)) => match next_chunk(&mut chunks)? {
            Some((b"VP8 ", vp8)) => validate_vp8(vp8, Some(expected_size)),
            _ => Err(malformed()),
        },
        _ => Err(malformed()),
    }
}

fn validate_vp8(payload: &[u8], expected_size: Option<(u32, u32)>) -> Result<(), LoadError> {
    let [width_low, width_high, height_low, height_high] = *payload
        .get(6..)
        .and_then(|bytes| bytes.first_chunk::<4>())
        .ok_or_else(malformed)?;
    let width = u32::from(u16::from_le_bytes([width_low, width_high]) & 0x3fff);
    let height = u32::from(u16::from_le_bytes([height_low, height_high]) & 0x3fff);
    validate_dimensions(width, height)?;
    if expected_size.is_some_and(|size| size != (width, height)) {
        return Err(malformed());
    }
    Ok(())
}

fn extended_dimensions(payload: &[u8], offset: usize) -> Result<(u32, u32), LoadError> {
    let [w0, w1, w2, h0, h1, h2] = *payload
        .get(offset..)
        .and_then(|bytes| bytes.first_chunk::<6>())
        .ok_or_else(malformed)?;
    Ok((
        u32::from_le_bytes([w0, w1, w2, 0]) + 1,
        u32::from_le_bytes([h0, h1, h2, 0]) + 1,
    ))
}

type RiffChunk<'a> = (&'a [u8; 4], &'a [u8]);

fn next_chunk<'a>(bytes: &mut &'a [u8]) -> Result<Option<RiffChunk<'a>>, LoadError> {
    if bytes.is_empty() {
        return Ok(None);
    }
    let (kind, tail) = bytes.split_first_chunk::<4>().ok_or_else(malformed)?;
    let (length, tail) = tail.split_first_chunk::<4>().ok_or_else(malformed)?;
    let length = u32::from_le_bytes(*length) as usize;
    let (chunk, rest) = tail.split_at_checked(length).ok_or_else(malformed)?;
    *bytes = rest.get(length % 2..).ok_or_else(malformed)?;
    Ok(Some((kind, chunk)))
}

fn malformed() -> LoadError {
    LoadError::Decode(ImageError::Decoding(DecodingError::new(
        ImageFormat::WebP.into(),
        "Malformed WebP frame or chunk header",
    )))
}
