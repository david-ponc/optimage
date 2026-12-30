use std::io::Cursor;
use std::path::Path;

use image::codecs::jpeg::JpegEncoder;
use image::codecs::webp::WebPEncoder;
use image::{ExtendedColorType, ImageFormat};

use crate::i18n::{Texts, fill_error};
use crate::settings::OptimizationLevel;
use crate::state::ProcessedOutput;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcessingError {
    ReadFile(String),
    UnsupportedFormat,
    NotOptimizable,
    InvalidPng(String),
    InvalidJpeg(String),
    InvalidWebp(String),
    EncodeJpeg(String),
    EncodeWebp(String),
    StartFailed(String),
}

impl ProcessingError {
    pub fn message(&self, texts: &Texts) -> String {
        match self {
            ProcessingError::ReadFile(error) => fill_error(texts.read_file_template, error),
            ProcessingError::UnsupportedFormat => texts.unsupported_format.to_string(),
            ProcessingError::NotOptimizable => texts.not_optimizable.to_string(),
            ProcessingError::InvalidPng(error) => fill_error(texts.invalid_png_template, error),
            ProcessingError::InvalidJpeg(error) => fill_error(texts.invalid_jpeg_template, error),
            ProcessingError::InvalidWebp(error) => fill_error(texts.invalid_webp_template, error),
            ProcessingError::EncodeJpeg(error) => fill_error(texts.encode_jpeg_template, error),
            ProcessingError::EncodeWebp(error) => fill_error(texts.encode_webp_template, error),
            ProcessingError::StartFailed(error) => fill_error(texts.start_failed_template, error),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub png_preset: u8,
    pub jpeg_quality: u8,
}

impl Settings {
    pub fn balanced() -> Self {
        Self {
            png_preset: 2,
            jpeg_quality: 80,
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self::balanced()
    }
}

impl From<OptimizationLevel> for Settings {
    fn from(level: OptimizationLevel) -> Self {
        match level {
            OptimizationLevel::Fast => Self {
                png_preset: 0,
                jpeg_quality: 70,
            },
            OptimizationLevel::Balanced => Self::balanced(),
            OptimizationLevel::MaxQuality => Self {
                png_preset: 6,
                jpeg_quality: 95,
            },
        }
    }
}

pub fn optimize(path: &Path, settings: &Settings) -> Result<ProcessedOutput, ProcessingError> {
    let bytes =
        std::fs::read(path).map_err(|error| ProcessingError::ReadFile(error.to_string()))?;
    optimize_bytes(&bytes, settings)
}

pub fn optimize_bytes(
    bytes: &[u8],
    settings: &Settings,
) -> Result<ProcessedOutput, ProcessingError> {
    let format = image::guess_format(bytes).map_err(|_| ProcessingError::UnsupportedFormat)?;
    let optimized = match format {
        ImageFormat::Png => optimize_png(bytes, settings.png_preset)?,
        ImageFormat::Jpeg => reencode_jpeg(bytes, settings.jpeg_quality)?,
        ImageFormat::WebP => reencode_webp_lossless(bytes)?,
        _ => return Err(ProcessingError::NotOptimizable),
    };
    Ok(ProcessedOutput {
        final_size_bytes: optimized.len() as u64,
        bytes: optimized,
    })
}

fn optimize_png(bytes: &[u8], preset: u8) -> Result<Vec<u8>, ProcessingError> {
    let options = oxipng::Options::from_preset(preset);
    oxipng::optimize_from_memory(bytes, &options)
        .map_err(|error| ProcessingError::InvalidPng(error.to_string()))
}

fn reencode_jpeg(bytes: &[u8], quality: u8) -> Result<Vec<u8>, ProcessingError> {
    let image = image::load_from_memory_with_format(bytes, ImageFormat::Jpeg)
        .map_err(|error| ProcessingError::InvalidJpeg(error.to_string()))?;
    let rgb = image.to_rgb8();
    let mut output = Vec::new();
    JpegEncoder::new_with_quality(&mut output, quality)
        .encode_image(&rgb)
        .map_err(|error| ProcessingError::EncodeJpeg(error.to_string()))?;
    Ok(output)
}

fn reencode_webp_lossless(bytes: &[u8]) -> Result<Vec<u8>, ProcessingError> {
    let image = image::load_from_memory_with_format(bytes, ImageFormat::WebP)
        .map_err(|error| ProcessingError::InvalidWebp(error.to_string()))?;
    let rgba = image.to_rgba8();
    let mut output = Vec::new();
    WebPEncoder::new_lossless(Cursor::new(&mut output))
        .encode(
            rgba.as_raw(),
            rgba.width(),
            rgba.height(),
            ExtendedColorType::Rgba8,
        )
        .map_err(|error| ProcessingError::EncodeWebp(error.to_string()))?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;
    use std::path::Path;

    use image::{DynamicImage, ImageBuffer, ImageFormat, Rgba};

    use super::{ProcessingError, Settings, optimize, optimize_bytes};
    use crate::i18n::{ENGLISH, SPANISH};
    use crate::settings::OptimizationLevel;

    fn sample_image() -> DynamicImage {
        DynamicImage::ImageRgba8(ImageBuffer::from_fn(32, 24, |x, y| {
            Rgba([(x * 8) as u8, (y * 10) as u8, ((x + y) * 4) as u8, 255])
        }))
    }

    fn encode(format: ImageFormat) -> Vec<u8> {
        let mut bytes = Vec::new();
        sample_image()
            .write_to(&mut Cursor::new(&mut bytes), format)
            .unwrap();
        bytes
    }

    #[test]
    fn balanced_settings_use_medium_png_and_jpeg_quality_80() {
        assert_eq!(
            Settings::balanced(),
            Settings {
                png_preset: 2,
                jpeg_quality: 80,
            }
        );
    }

    #[test]
    fn optimization_levels_map_to_presets() {
        assert_eq!(
            Settings::from(OptimizationLevel::Fast),
            Settings {
                png_preset: 0,
                jpeg_quality: 70,
            }
        );
        assert_eq!(
            Settings::from(OptimizationLevel::Balanced),
            Settings::balanced()
        );
        assert_eq!(
            Settings::from(OptimizationLevel::MaxQuality),
            Settings {
                png_preset: 6,
                jpeg_quality: 95,
            }
        );
    }

    #[test]
    fn optimizes_png_without_changing_its_pixels() {
        let original = encode(ImageFormat::Png);

        let output = optimize_bytes(&original, &Settings::balanced()).unwrap();

        assert_eq!(output.final_size_bytes, output.bytes.len() as u64);
        let decoded = image::load_from_memory_with_format(&output.bytes, ImageFormat::Png)
            .unwrap()
            .to_rgba8();
        assert_eq!(decoded, sample_image().to_rgba8());
    }

    #[test]
    fn reencodes_jpeg_keeping_its_format_and_dimensions() {
        let original = encode(ImageFormat::Jpeg);

        let output = optimize_bytes(&original, &Settings::balanced()).unwrap();

        assert_eq!(guess(&output.bytes), ImageFormat::Jpeg);
        let decoded =
            image::load_from_memory_with_format(&output.bytes, ImageFormat::Jpeg).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (32, 24));
    }

    #[test]
    fn reencodes_webp_keeping_its_format_and_pixels() {
        let original = encode(ImageFormat::WebP);

        let output = optimize_bytes(&original, &Settings::balanced()).unwrap();

        assert_eq!(guess(&output.bytes), ImageFormat::WebP);
        let decoded = image::load_from_memory_with_format(&output.bytes, ImageFormat::WebP)
            .unwrap()
            .to_rgba8();
        assert_eq!(decoded, sample_image().to_rgba8());
    }

    #[test]
    fn corrupt_png_fails_with_a_reason() {
        let mut corrupt = encode(ImageFormat::Png);
        corrupt.truncate(corrupt.len() / 2);

        let error = optimize_bytes(&corrupt, &Settings::balanced()).unwrap_err();

        assert!(matches!(error, ProcessingError::InvalidPng(_)), "{error:?}");
        assert!(error.message(&SPANISH).starts_with("PNG inválido: "));
        assert!(error.message(&ENGLISH).starts_with("Invalid PNG: "));
    }

    #[test]
    fn corrupt_jpeg_fails_with_a_reason() {
        let mut corrupt = encode(ImageFormat::Jpeg);
        corrupt.truncate(corrupt.len() / 2);

        let error = optimize_bytes(&corrupt, &Settings::balanced()).unwrap_err();

        assert!(
            matches!(error, ProcessingError::InvalidJpeg(_)),
            "{error:?}"
        );
        assert!(error.message(&SPANISH).starts_with("JPEG inválido: "));
        assert!(error.message(&ENGLISH).starts_with("Invalid JPEG: "));
    }

    #[test]
    fn non_optimizable_formats_fail_with_a_reason() {
        let gif = b"GIF89a\x01\x00\x01\x00\x00\x00\x00;".to_vec();

        let error = optimize_bytes(&gif, &Settings::balanced()).unwrap_err();

        assert_eq!(error, ProcessingError::NotOptimizable);
        assert_eq!(error.message(&SPANISH), "formato no optimizable");
        assert_eq!(error.message(&ENGLISH), "format cannot be optimized");
    }

    #[test]
    fn unknown_formats_fail_with_a_reason() {
        let error = optimize_bytes(b"not an image", &Settings::balanced()).unwrap_err();

        assert_eq!(error, ProcessingError::UnsupportedFormat);
        assert_eq!(error.message(&SPANISH), "formato no soportado");
        assert_eq!(error.message(&ENGLISH), "unsupported format");
    }

    #[test]
    fn missing_files_fail_with_a_reason() {
        let error = optimize(
            Path::new("optimage-missing-file.png"),
            &Settings::balanced(),
        )
        .unwrap_err();

        assert!(matches!(error, ProcessingError::ReadFile(_)), "{error:?}");
        assert!(
            error
                .message(&SPANISH)
                .starts_with("no se pudo leer el archivo: ")
        );
        assert!(
            error
                .message(&ENGLISH)
                .starts_with("could not read the file: ")
        );
    }

    fn guess(bytes: &[u8]) -> ImageFormat {
        image::guess_format(bytes).unwrap()
    }
}
