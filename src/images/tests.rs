use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use image::codecs::gif::GifEncoder;
use image::{DynamicImage, Frame, ImageFormat, Rgb, RgbImage, Rgba, RgbaImage};

use super::{LoadError, decoder, load, loader};

pub(crate) struct TestDir(PathBuf);

impl TestDir {
    pub(crate) fn new() -> Self {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
        loop {
            let dir = std::env::temp_dir().join(format!(
                "azalea-test-{}-{}",
                std::process::id(),
                NEXT_ID.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&dir) {
                Ok(()) => return Self(dir),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("could not create test directory: {error}"),
            }
        }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!("could not remove test directory: {error}");
        }
    }
}

fn encoded(format: ImageFormat, width: u32, height: u32) -> Vec<u8> {
    let source = DynamicImage::ImageRgb8(RgbImage::from_pixel(width, height, Rgb([200, 105, 45])));
    let mut buffer = Cursor::new(Vec::new());
    source.write_to(&mut buffer, format).unwrap();
    buffer.into_inner()
}

#[test]
fn each_supported_codec_opens_landscape_and_portrait_files_by_signature() {
    let dir = TestDir::new();
    let path = dir.path().join("雪 at dusk.dat");
    for format in [
        ImageFormat::Jpeg,
        ImageFormat::Png,
        ImageFormat::WebP,
        ImageFormat::Gif,
        ImageFormat::Bmp,
        ImageFormat::Tiff,
    ] {
        for (width, height) in [(17, 9), (2, 15)] {
            fs::write(&path, encoded(format, width, height)).unwrap();
            let image = load(&path).unwrap().into_rgba8();
            assert_eq!(image.dimensions(), (width, height), "{format:?}");
            let tolerance = u8::from(format == ImageFormat::Jpeg) * 3;
            for pixel in image.pixels() {
                for (&actual, expected) in pixel.0.iter().zip([200, 105, 45, 255]) {
                    assert!(
                        actual.abs_diff(expected) <= tolerance,
                        "{format:?}: {pixel:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn gif_displays_only_the_first_of_two_different_frames() {
    let mut bytes = Vec::new();
    let red = Rgba([255, 0, 0, 255]);
    let blue = Rgba([0, 0, 255, 255]);
    GifEncoder::new(&mut bytes)
        .encode_frames([red, blue].map(|color| Frame::new(RgbaImage::from_pixel(3, 2, color))))
        .unwrap();
    let image = decoder::decode(&bytes).unwrap().into_rgba8();
    assert_eq!(image.dimensions(), (3, 2));
    assert!(image.pixels().all(|&pixel| pixel == red));
}

const LOSSY_WEBP: &[u8] = include_bytes!("../../tests/fixtures/solid-lossy.webp");

fn riff_chunk(out: &mut Vec<u8>, kind: &[u8; 4], payload: &[u8]) {
    out.extend_from_slice(kind);
    out.extend_from_slice(&u32::try_from(payload.len()).unwrap().to_le_bytes());
    out.extend_from_slice(payload);
    if payload.len() % 2 == 1 {
        out.push(0);
    }
}

fn extended_webp(flags: u8, chunks: &[u8]) -> Vec<u8> {
    let mut bytes = b"RIFF\0\0\0\0WEBP".to_vec();
    riff_chunk(&mut bytes, b"VP8X", &[flags, 0, 0, 0, 7, 0, 0, 3, 0, 0]);
    bytes.extend_from_slice(chunks);
    let size = u32::try_from(bytes.len() - 8).unwrap();
    bytes[4..8].copy_from_slice(&size.to_le_bytes());
    bytes
}

fn assert_lossy_orange(bytes: &[u8]) {
    let image = decoder::decode(bytes).unwrap().into_rgba8();
    assert_eq!(image.dimensions(), (8, 4));
    for pixel in image.pixels() {
        for (&actual, expected) in pixel.0.iter().zip([204, 102, 0, 255]) {
            assert!(actual.abs_diff(expected) < 5, "{pixel:?}");
        }
    }
}

#[test]
fn decodes_simple_and_extended_lossy_webp() {
    assert_lossy_orange(LOSSY_WEBP);
    let mut chunks = Vec::new();
    riff_chunk(&mut chunks, b"TEST", b"odd");
    chunks.extend_from_slice(&LOSSY_WEBP[12..]);
    assert_lossy_orange(&extended_webp(0, &chunks));
}

#[test]
fn decodes_only_the_first_frame_of_an_animated_webp() {
    let mut chunks = Vec::new();
    riff_chunk(&mut chunks, b"ANIM", &[0; 6]);
    let mut frame = vec![0, 0, 0, 0, 0, 0, 7, 0, 0, 3, 0, 0, 100, 0, 0, 2];
    frame.extend_from_slice(&LOSSY_WEBP[12..]);
    riff_chunk(&mut chunks, b"ANMF", &frame);
    frame.truncate(16);
    frame.extend_from_slice(&encoded(ImageFormat::WebP, 8, 4)[12..]);
    riff_chunk(&mut chunks, b"ANMF", &frame);
    assert_lossy_orange(&extended_webp(2, &chunks));
}

#[test]
fn rejects_lossy_webp_with_an_over_limit_or_mismatched_frame_header() {
    let mut vp8_chunk = LOSSY_WEBP[12..].to_vec();
    let width = u16::try_from(decoder::MAX_SIDE + 1).unwrap();
    vp8_chunk[14..16].copy_from_slice(&width.to_le_bytes());
    assert!(matches!(
        decoder::decode(&extended_webp(0, &vp8_chunk)),
        Err(LoadError::InvalidDimensions)
    ));

    vp8_chunk[14..16].copy_from_slice(&16u16.to_le_bytes());
    assert!(matches!(
        decoder::decode(&extended_webp(0, &vp8_chunk)),
        Err(LoadError::Decode(_))
    ));
}

#[test]
fn rejects_truncated_webp_chunks_and_an_inconsistent_animated_alpha_frame() {
    assert!(matches!(
        decoder::decode(&LOSSY_WEBP[..25]),
        Err(LoadError::Decode(_))
    ));
    let mut chunks = Vec::new();
    riff_chunk(&mut chunks, b"ANIM", &[0; 6]);
    let mut frame = vec![0, 0, 0, 0, 0, 0, 3, 0, 0, 3, 0, 0, 100, 0, 0, 2];
    let mut alpha = vec![255; 17];
    alpha[0] = 0;
    riff_chunk(&mut frame, b"ALPH", &alpha);
    frame.extend_from_slice(&LOSSY_WEBP[12..]);
    riff_chunk(&mut chunks, b"ANMF", &frame);
    assert!(matches!(
        decoder::decode(&extended_webp(0x12, &chunks)),
        Err(LoadError::Decode(_))
    ));
}

#[test]
fn preserves_alpha_and_pixel_order_in_a_tiny_png() {
    let mut bytes = Cursor::new(Vec::new());
    let pixels = RgbaImage::from_raw(1, 2, vec![9, 40, 7, 120, 0, 0, 0, 0]).unwrap();
    DynamicImage::ImageRgba8(pixels.clone())
        .write_to(&mut bytes, ImageFormat::Png)
        .unwrap();
    assert_eq!(
        decoder::decode(bytes.get_ref()).unwrap().into_rgba8(),
        pixels
    );
}

#[test]
fn reports_missing_files_and_inaccessible_paths_as_io_errors() {
    let dir = TestDir::new();
    let path = dir.path().join("missing.png");
    assert!(matches!(
        load(&path),
        Err(LoadError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound
    ));
    fs::write(&path, b"file").unwrap();
    assert!(matches!(
        load(&path.join("child.png")),
        Err(LoadError::Io(_))
    ));
}

#[cfg(unix)]
#[test]
fn honors_operating_system_read_permissions() {
    use std::os::unix::fs::PermissionsExt as _;

    let dir = TestDir::new();
    let path = dir.path().join("private.png");
    fs::write(&path, encoded(ImageFormat::Png, 2, 3)).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    // A privileged runner may be allowed to read files without permission bits.
    match fs::File::open(&path) {
        Ok(_) => assert_eq!(load(&path).unwrap().into_rgba8().dimensions(), (2, 3)),
        Err(error) => {
            assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
            assert!(
                matches!(load(&path), Err(LoadError::Io(error)) if error.kind() == std::io::ErrorKind::PermissionDenied)
            );
        }
    }
}

#[test]
fn rejects_directories_and_empty_files() {
    let dir = TestDir::new();
    assert!(matches!(load(dir.path()), Err(LoadError::NotAFile)));
    let path = dir.path().join("empty.jpg");
    fs::write(&path, []).unwrap();
    assert!(matches!(load(&path), Err(LoadError::EmptyFile)));
}

#[cfg(target_os = "linux")]
#[test]
fn refuses_to_read_character_devices() {
    assert!(matches!(
        load(Path::new("/dev/zero")),
        Err(LoadError::NotAFile)
    ));
}

#[test]
fn rejects_encoded_files_over_the_size_limit_before_reading() {
    let dir = TestDir::new();
    let path = dir.path().join("oversize.jpg");
    fs::File::create(&path)
        .unwrap()
        .set_len(loader::MAX_FILE_BYTES + 1)
        .unwrap();
    assert!(matches!(load(&path), Err(LoadError::FileTooLarge)));
}

#[test]
fn rejects_unknown_and_disallowed_signatures_despite_a_supported_extension() {
    let dir = TestDir::new();
    let path = dir.path().join("pretends-to-be.png");
    for bytes in [b"plain text".as_slice(), b"qoif\0\0\0\x01\0\0\0\x01"] {
        fs::write(&path, bytes).unwrap();
        assert!(matches!(load(&path), Err(LoadError::UnsupportedFormat)));
    }
}

#[test]
fn reports_truncated_or_damaged_supported_formats_as_decode_errors() {
    assert!(matches!(
        decoder::decode(b"\x89PNG\r\n\x1a\n"),
        Err(LoadError::Decode(_))
    ));
    let mut jpeg = encoded(ImageFormat::Jpeg, 2, 2);
    jpeg.truncate(12);
    assert!(matches!(decoder::decode(&jpeg), Err(LoadError::Decode(_))));
}

#[test]
fn rejects_bmp_headers_advertising_oversize_dimensions_or_pixel_counts() {
    let mut bmp = encoded(ImageFormat::Bmp, 3, 4);
    bmp[18..22].copy_from_slice(&(decoder::MAX_SIDE + 1).to_le_bytes());
    assert!(matches!(
        decoder::decode(&bmp),
        Err(LoadError::InvalidDimensions)
    ));

    bmp[18..22].copy_from_slice(&decoder::MAX_SIDE.to_le_bytes());
    bmp[22..26].copy_from_slice(&decoder::MAX_SIDE.to_le_bytes());
    assert!(matches!(
        decoder::decode(&bmp),
        Err(LoadError::ResourceLimit)
    ));
}

#[test]
fn validates_inclusive_dimension_and_pixel_boundaries_without_overflow() {
    let max_side = decoder::MAX_SIDE;
    let max_height_at_full_width =
        u32::try_from(decoder::MAX_PIXELS / u64::from(max_side)).unwrap();
    for (width, height) in [(1, 1), (max_side, max_height_at_full_width), (1, max_side)] {
        assert!(decoder::validate_dimensions(width, height).is_ok());
    }
    for (width, height) in [(0, 1), (1, 0), (1, max_side + 1), (u32::MAX, u32::MAX)] {
        assert!(matches!(
            decoder::validate_dimensions(width, height),
            Err(LoadError::InvalidDimensions)
        ));
    }
    assert!(matches!(
        decoder::validate_dimensions(max_side, max_height_at_full_width + 1),
        Err(LoadError::ResourceLimit)
    ));
}
