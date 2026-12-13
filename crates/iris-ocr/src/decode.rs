use std::io::Cursor;

use iris_domain::ports::OcrError;
use png::{ColorType, Decoder, Transformations};

const GRAYSCALE_ALPHA_CHANNELS: usize = 2;

pub(crate) struct DecodedImage {
    pub(crate) pixels: Vec<u8>,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

pub(crate) fn decode_png(bytes: &[u8]) -> Result<DecodedImage, OcrError> {
    let mut decoder = Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(Transformations::EXPAND | Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|_| OcrError::InvalidImage)?;
    let size = reader.output_buffer_size().ok_or(OcrError::InvalidImage)?;
    let mut buffer = vec![0; size];
    let info = reader
        .next_frame(&mut buffer)
        .map_err(|_| OcrError::InvalidImage)?;
    buffer.truncate(info.buffer_size());
    let pixels = match info.color_type {
        ColorType::GrayscaleAlpha => buffer
            .as_chunks::<GRAYSCALE_ALPHA_CHANNELS>()
            .0
            .iter()
            .map(|[gray, _alpha]| *gray)
            .collect(),
        ColorType::Grayscale | ColorType::Rgb | ColorType::Rgba => buffer,
        ColorType::Indexed => return Err(OcrError::InvalidImage),
    };
    Ok(DecodedImage {
        pixels,
        width: info.width,
        height: info.height,
    })
}
