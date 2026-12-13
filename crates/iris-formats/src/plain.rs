use iris_domain::document::BlockKind;

use crate::segment::{Segment, Target, normalize_whitespace};

const BYTE_ORDER_MARK: &str = "\u{feff}";

pub(crate) fn decode_text(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(text) => text
            .strip_prefix(BYTE_ORDER_MARK)
            .unwrap_or(text)
            .to_owned(),
        Err(_) => bytes.iter().map(|byte| char::from(*byte)).collect(),
    }
}

pub(crate) fn read_plain(bytes: &[u8]) -> Vec<Segment> {
    let text = decode_text(bytes);
    let mut segments = Vec::new();
    let mut paragraph = String::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            push_paragraph(&mut paragraph, &mut segments);
        } else {
            paragraph.push(' ');
            paragraph.push_str(line);
        }
    }
    push_paragraph(&mut paragraph, &mut segments);
    segments
}

fn push_paragraph(paragraph: &mut String, segments: &mut Vec<Segment>) {
    let text = normalize_whitespace(paragraph);
    paragraph.clear();
    if !text.is_empty() {
        segments.push(Segment {
            kind: BlockKind::Paragraph,
            text,
            target: Target::Fixed,
        });
    }
}
