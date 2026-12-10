mod decoder;
mod loader;

use std::fmt;
use std::io;
use std::path::Path;

use image::error::LimitErrorKind;
use image::{DynamicImage, ImageError};

#[derive(Debug)]
pub(crate) enum LoadError {
    Io(io::Error),
    NotAFile,
    EmptyFile,
    UnsupportedFormat,
    UnsupportedEncoding(ImageError),
    Decode(ImageError),
    InvalidDimensions,
    FileTooLarge,
    ResourceLimit,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "Could not read the image file ({error})."),
            Self::NotAFile => write!(f, "The path must point to a regular file."),
            Self::EmptyFile => write!(f, "The image file is empty."),
            Self::UnsupportedFormat => write!(f, "Unsupported image format."),
            Self::UnsupportedEncoding(error) => write!(f, "Unsupported image encoding ({error})."),
            Self::Decode(error) => write!(f, "Could not decode the image ({error})."),
            Self::InvalidDimensions => write!(
                f,
                "Invalid image dimensions. Each side must be 1 to {} pixels.",
                decoder::MAX_SIDE
            ),
            Self::FileTooLarge => write!(
                f,
                "The image file exceeds the {} MiB size limit.",
                loader::MAX_FILE_BYTES / (1024 * 1024)
            ),
            Self::ResourceLimit => write!(f, "The image exceeds the available decoding resources."),
        }
    }
}

impl From<io::Error> for LoadError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<ImageError> for LoadError {
    fn from(error: ImageError) -> Self {
        // The codec only reads an in-memory snapshot. Its I/O errors describe malformed data.
        match error {
            ImageError::Limits(error) if error.kind() == LimitErrorKind::DimensionError => {
                Self::InvalidDimensions
            }
            ImageError::Limits(_) => Self::ResourceLimit,
            ImageError::Unsupported(_) => Self::UnsupportedEncoding(error),
            _ => Self::Decode(error),
        }
    }
}

pub(crate) fn load(path: &Path) -> Result<DynamicImage, LoadError> {
    decoder::decode(&loader::read(path)?)
}

#[cfg(test)]
pub(crate) mod tests;
