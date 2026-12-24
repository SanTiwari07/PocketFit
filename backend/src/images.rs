//! Pixel and memory bounds before decompression. Clear EXIF on inputs only.

use crate::error::{ApiResult, Problem};
use axum::{body::Bytes, http::StatusCode};
use image::{
    DynamicImage, ImageDecoder, ImageFormat, Limits, RgbImage,
    codecs::{
        jpeg::{JpegDecoder, JpegEncoder},
        png::PngDecoder,
        webp::WebPDecoder,
    },
};
use std::io::Cursor;

pub const MAX_FILE: usize = 4_000_000;
pub const MAX_RESULT: usize = 20_000_000;
const MAX_EDGE: u32 = 8192;
const MAX_PIXELS: u64 = 12_000_000;

#[derive(Clone)]
pub struct Photo {
    pub bytes: Bytes,
    pub mime: &'static str,
}

impl Photo {
    pub fn checked(bytes: Bytes, mime: &str, max_size: usize) -> ApiResult<Self> {
        if bytes.len() > max_size {
            return Err(Problem::too_large());
        }
        let mime = match (mime, image::guess_format(&bytes)) {
            ("image/jpeg", Ok(ImageFormat::Jpeg)) => "image/jpeg",
            ("image/png", Ok(ImageFormat::Png)) => "image/png",
            ("image/jpeg" | "image/png", _) => return Err(Problem::bad_image()),
            _ => {
                return Err(Problem::new(
                    StatusCode::UNSUPPORTED_MEDIA_TYPE,
                    "UNSUPPORTED_IMAGE",
                    "Use a JPEG or PNG image.",
                ));
            }
        };
        Ok(Self { bytes, mime })
    }

    /// A finished, already paid result. Trust its signature over a mislabelled header
    /// and keep the original bytes with their provenance metadata.
    pub fn result(bytes: Bytes) -> ApiResult<Self> {
        let mime = match image::guess_format(&bytes) {
            Ok(ImageFormat::Jpeg) => "image/jpeg",
            Ok(ImageFormat::Png) => "image/png",
            Ok(ImageFormat::WebP) => "image/webp",
            _ => return Err(Problem::bad_image()),
        };
        Ok(Self { bytes, mime })
    }

    pub fn decode(&self) -> ApiResult<RgbImage> {
        let reader = Cursor::new(&self.bytes);
        let mut limits = Limits::default();
        limits.max_image_width = Some(MAX_EDGE);
        limits.max_image_height = Some(MAX_EDGE);
        limits.max_alloc = Some(96_000_000);
        let image = if self.mime == "image/png" {
            let png = PngDecoder::with_limits(reader, limits).map_err(decode_error)?;
            if png.is_apng().map_err(decode_error)? {
                return Err(Problem::bad_image());
            }
            decode(png)?
        } else if self.mime == "image/webp" {
            // Only results. Inputs are limited to JPEG and PNG before this point.
            let mut webp = WebPDecoder::new(reader).map_err(decode_error)?;
            webp.set_limits(limits).map_err(decode_error)?;
            decode(webp)?
        } else {
            let mut jpeg = JpegDecoder::new(reader).map_err(decode_error)?;
            jpeg.set_limits(limits).map_err(decode_error)?;
            decode(jpeg)?
        };
        // Transparent pixels can contain hidden RGB. Match a white browser backdrop.
        if image.color().has_alpha() {
            let pixels = image.into_rgba8();
            let mut rgb = RgbImage::new(pixels.width(), pixels.height());
            for (src, dst) in pixels.pixels().zip(rgb.pixels_mut()) {
                let alpha = u16::from(src[3]);
                for i in 0..3 {
                    dst[i] = (255 - ((255 - u16::from(src[i])) * alpha + 127) / 255) as u8;
                }
            }
            Ok(rgb)
        } else {
            Ok(image.into_rgb8())
        }
    }

    pub fn for_provider(self) -> ApiResult<Bytes> {
        let mut rgb = self.decode()?;
        if rgb.width().max(rgb.height()) > 1600 {
            rgb = image::imageops::thumbnail(
                &rgb,
                1600 * rgb.width() / rgb.width().max(rgb.height()),
                1600 * rgb.height() / rgb.width().max(rgb.height()),
            );
        }
        let mut bytes = Vec::new();
        JpegEncoder::new_with_quality(&mut bytes, 90)
            .encode_image(&rgb)
            .map_err(decode_error)?;
        if bytes.len() > MAX_FILE {
            return Err(Problem::too_large());
        }
        Ok(Bytes::from(bytes))
    }
}

fn decode(mut decoder: impl ImageDecoder) -> ApiResult<DynamicImage> {
    let (width, height) = decoder.dimensions();
    if u64::from(width) * u64::from(height) > MAX_PIXELS || width.max(height) > MAX_EDGE {
        return Err(Problem::too_large());
    }
    if width.min(height) < 128 {
        return Err(Problem::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "IMAGE_TOO_SMALL",
            "Use an image at least 128 pixels each way.",
        ));
    }
    let orientation = decoder.orientation().map_err(decode_error)?;
    let mut image = DynamicImage::from_decoder(decoder).map_err(decode_error)?;
    image.apply_orientation(orientation);
    Ok(image)
}

fn decode_error(error: image::ImageError) -> Problem {
    match error {
        image::ImageError::Limits(_) => Problem::too_large(),
        _ => Problem::bad_image(),
    }
}
