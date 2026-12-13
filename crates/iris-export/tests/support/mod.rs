#![allow(dead_code, clippy::unwrap_used)]

use iris_domain::book::{BookBlock, BookChapter, BookHeading, BookIr, ExportImage};
use iris_domain::document::BlockKind;
use iris_domain::language::LanguageCode;
use iris_domain::table::{TableCell, TableGrid};

pub const IMAGE_WIDTH_PX: u32 = 4;
pub const IMAGE_HEIGHT_PX: u32 = 2;
pub const HOSTILE_TEXT: &str =
    "#panic(\"boom\") $x^2$ [link] \\ *bold* _it_ @ref <label> `code` ~ & \" ' = - + / // /* */";

pub fn heading(text: &str) -> BookHeading {
    BookHeading {
        text: text.to_owned(),
        original: None,
    }
}

pub fn chapter(title: Option<&str>, blocks: Vec<BookBlock>) -> BookChapter {
    BookChapter {
        title: title.map(heading),
        blocks,
    }
}

pub fn book(chapters: Vec<BookChapter>) -> BookIr {
    BookIr {
        title: "El libro".to_owned(),
        author: Some("Ana Autora".to_owned()),
        source_lang: LanguageCode::parse("en").unwrap(),
        target_lang: LanguageCode::parse("es").unwrap(),
        chapters,
    }
}

pub fn paragraph(text: &str) -> BookBlock {
    BookBlock::new(BlockKind::Paragraph, text)
}

pub fn table_json(header_rows: usize, rows: &[&[&str]]) -> String {
    TableGrid {
        header_rows,
        rows: rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|text| TableCell {
                        text: (*text).to_owned(),
                    })
                    .collect()
            })
            .collect(),
    }
    .to_json()
}

pub fn png_bytes() -> Vec<u8> {
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, IMAGE_WIDTH_PX, IMAGE_HEIGHT_PX);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        let pixels = vec![200u8; (IMAGE_WIDTH_PX * IMAGE_HEIGHT_PX * 4) as usize];
        writer.write_image_data(&pixels).unwrap();
    }
    bytes
}

pub fn image() -> ExportImage {
    ExportImage {
        png: png_bytes(),
        width_px: IMAGE_WIDTH_PX,
        height_px: IMAGE_HEIGHT_PX,
    }
}

pub fn figure(caption: &str) -> BookBlock {
    BookBlock::new(BlockKind::Figure, caption).with_image(image())
}
