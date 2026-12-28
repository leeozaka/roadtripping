use base64::{Engine, engine::general_purpose::STANDARD};
use image::{
    DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits, codecs::jpeg::JpegEncoder,
};
use serde::{Deserialize, Serialize};
use std::io::Cursor;

const MAX_UPLOAD: usize = 1_048_576;

#[derive(Default, Serialize, Deserialize)]
pub struct TravelerProfile {
    pub age: Option<u8>,
    pub photo: Option<String>,
}

#[derive(Default, Deserialize)]
pub struct ProfileInput {
    pub age: Option<String>,
    pub photo: Option<String>,
    #[serde(default)]
    pub remove_photo: bool,
}

impl ProfileInput {
    pub fn apply(self, mut current: TravelerProfile) -> Result<TravelerProfile, &'static str> {
        if self.remove_photo && self.photo.is_some() {
            return Err("Choose either a new photo or remove the current photo.");
        }
        if let Some(age) = self.age {
            let age = age.trim();
            current.age = if age.is_empty() {
                None
            } else {
                Some(
                    age.parse::<u8>()
                        .ok()
                        .filter(|value| *value <= 125)
                        .ok_or("Enter an age in whole years between 0 and 125.")?,
                )
            };
        }
        if let Some(encoded) = self.photo {
            current.photo = Some(thumbnail(&encoded)?);
        } else if self.remove_photo {
            current.photo = None;
        }
        Ok(current)
    }
}

fn thumbnail(encoded: &str) -> Result<String, &'static str> {
    let invalid = "Upload a valid JPEG or PNG photo no larger than 1 MB and 4096 pixels per side.";
    if encoded.len() > MAX_UPLOAD.div_ceil(3) * 4 {
        return Err(invalid);
    }
    let bytes = STANDARD.decode(encoded).map_err(|_| invalid)?;
    if bytes.len() > MAX_UPLOAD {
        return Err(invalid);
    }
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| invalid)?;
    if !matches!(reader.format(), Some(ImageFormat::Jpeg | ImageFormat::Png)) {
        return Err(invalid);
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits.clone());
    let mut decoder = reader.into_decoder().map_err(|_| invalid)?;
    limits.reserve(decoder.total_bytes()).map_err(|_| invalid)?;
    decoder.set_limits(limits).map_err(|_| invalid)?;
    let orientation = decoder.orientation().map_err(|_| invalid)?;
    let mut image = DynamicImage::from_decoder(decoder)
        .map_err(|_| invalid)?
        .thumbnail(256, 256);
    image.apply_orientation(orientation);
    let image = image.to_rgb8();
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, 80)
        .encode_image(&image)
        .map_err(|_| invalid)?;
    Ok(STANDARD.encode(jpeg))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_png_to_bounded_jpeg_and_rejects_invalid_inputs() {
        let input = image::RgbImage::from_pixel(640, 320, image::Rgb([210, 150, 50]));
        let mut png = Cursor::new(Vec::new());
        input.write_to(&mut png, ImageFormat::Png).unwrap();
        let encoded = thumbnail(&STANDARD.encode(png.into_inner())).unwrap();
        let jpeg = STANDARD.decode(encoded).unwrap();
        let image = image::load_from_memory_with_format(&jpeg, ImageFormat::Jpeg).unwrap();
        assert_eq!((image.width(), image.height()), (256, 128));
        assert!(thumbnail(&STANDARD.encode("<svg/>")).is_err());
        assert!(thumbnail(&"A".repeat(MAX_UPLOAD * 2)).is_err());
    }
}
