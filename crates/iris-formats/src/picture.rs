use std::io::Cursor;

use image::imageops::FilterType;
use image::{ImageFormat, ImageReader};
use iris_domain::library::RenderedPage;

const MAX_DECODED_BYTES: u64 = 256 * 1024 * 1024;

pub(crate) fn fit_png(bytes: &[u8], width_px: u32) -> Option<RenderedPage> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(MAX_DECODED_BYTES);
    reader.limits(limits);
    let decoded = reader.decode().ok()?;
    let fitted = if decoded.width() > width_px && width_px > 0 {
        decoded.resize(width_px, u32::MAX, FilterType::Triangle)
    } else {
        decoded
    };
    let mut png = Vec::new();
    fitted
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .ok()?;
    Some(RenderedPage {
        png,
        width_px: fitted.width(),
        height_px: fitted.height(),
    })
}
