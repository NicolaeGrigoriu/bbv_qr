use std::io::Cursor;

use image::{ImageFormat, Luma};
use qrcode::{EcLevel, QrCode as Matrix};

use crate::qr_codes::QrCode;

pub fn png(qr_code: &QrCode) -> laravel::Result<Vec<u8>> {
    let image = Matrix::with_error_correction_level(&qr_code.url, EcLevel::M)?
        .render::<Luma<u8>>()
        .min_dimensions(512, 512)
        .build();

    let mut png = Vec::new();
    image.write_to(&mut Cursor::new(&mut png), ImageFormat::Png)?;

    Ok(png)
}

pub fn file_name(qr_code: &QrCode) -> String {
    let stem = qr_code
        .label
        .as_deref()
        .map(slug)
        .filter(|slug| !slug.is_empty())
        .unwrap_or_else(|| format!("qr-{}", qr_code.id));

    format!("{stem}.png")
}

fn slug(text: &str) -> String {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect::<Vec<_>>()
        .join("-")
}
