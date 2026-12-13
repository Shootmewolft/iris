use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use iris_domain::book::{BookBlock, BookIr, ExportImage, ExportLayout};
use iris_domain::document::BlockKind;
use iris_domain::ports::ExportError;
use iris_domain::table::{TableCell, TableGrid};

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1A, b'\n'];
const PNG_DATA_URL_PREFIX: &str = "data:image/png;base64,";
const WORD_SEPARATOR: &str = " ";

pub(crate) enum Item<'a> {
    List(Vec<&'a BookBlock>),
    Single(&'a BookBlock),
}

pub(crate) fn items(blocks: &[BookBlock]) -> Vec<Item<'_>> {
    let mut items: Vec<Item<'_>> = Vec::new();
    for block in blocks {
        match items.last_mut() {
            Some(Item::List(list)) if block.kind == BlockKind::ListItem => list.push(block),
            _ if block.kind == BlockKind::ListItem => items.push(Item::List(vec![block])),
            _ => items.push(Item::Single(block)),
        }
    }
    items
}

pub(crate) fn prose(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(WORD_SEPARATOR)
}

pub(crate) fn verbatim(text: &str) -> &str {
    text.trim_matches(|ch| ch == '\n' || ch == '\r')
}

pub(crate) fn is_verbatim(kind: BlockKind) -> bool {
    matches!(kind, BlockKind::Code | BlockKind::Formula)
}

pub(crate) fn is_note(kind: BlockKind) -> bool {
    matches!(
        kind,
        BlockKind::Caption | BlockKind::Footnote | BlockKind::Reference
    )
}

pub(crate) fn table(text: &str) -> Option<TableGrid> {
    TableGrid::from_json(text)
        .ok()
        .filter(|grid| column_count(grid) > 0)
}

pub(crate) fn column_count(grid: &TableGrid) -> usize {
    grid.rows.iter().map(Vec::len).max().unwrap_or_default()
}

pub(crate) fn padded_row(row: &[TableCell], columns: usize) -> Vec<&str> {
    (0..columns)
        .map(|index| row.get(index).map_or("", |cell| cell.text.as_str()))
        .collect()
}

pub(crate) fn original_of(block: &BookBlock, layout: ExportLayout) -> Option<&str> {
    match layout {
        ExportLayout::Bilingual => block.distinct_original(),
        ExportLayout::TranslationOnly => None,
    }
}

pub(crate) fn shown_original(original: Option<&str>, layout: ExportLayout) -> Option<&str> {
    match layout {
        ExportLayout::Bilingual => original,
        ExportLayout::TranslationOnly => None,
    }
}

pub(crate) fn data_url(image: &ExportImage) -> String {
    format!("{PNG_DATA_URL_PREFIX}{}", STANDARD.encode(&image.png))
}

pub(crate) fn validate_images(book: &BookIr) -> Result<(), ExportError> {
    let all_png = book
        .chapters
        .iter()
        .flat_map(|chapter| &chapter.blocks)
        .filter_map(|block| block.image.as_ref())
        .all(|image| image.png.starts_with(&PNG_SIGNATURE));
    if all_png {
        Ok(())
    } else {
        Err(ExportError::InvalidImage)
    }
}

pub(crate) fn is_allowed_char(ch: char) -> bool {
    !ch.is_control() || matches!(ch, '\n' | '\t')
}
