use std::collections::HashMap;

use iris_domain::document::BlockKind;
use iris_domain::table::{TableCell, TableGrid};

use crate::archive::Archive;
use crate::error::FormatError;
use crate::segment::{Segment, Target, empty_cell, normalize_whitespace, pad_rows};
use crate::xml::{Element, Node, XmlDocument};

const CONTENT_PART: &str = "content.xml";
const META_PART: &str = "meta.xml";
const TEXT_BODY: &str = "office:text";
const AUTOMATIC_STYLES: &str = "office:automatic-styles";
const HEADING: &str = "text:h";
const PARAGRAPH: &str = "text:p";
const LIST: &str = "text:list";
const LIST_ITEM: &str = "text:list-item";
const LIST_HEADER: &str = "text:list-header";
const SECTION: &str = "text:section";
const TABLE: &str = "table:table";
const ROW: &str = "table:table-row";
const CELL: &str = "table:table-cell";
const COVERED_CELL: &str = "table:covered-table-cell";
const HEADER_ROWS: &str = "table:table-header-rows";
const ROW_GROUPS: [&str; 2] = ["table:table-rows", "table:table-row-group"];
const SPACES: &str = "text:s";
const SPACE_COUNT: &str = "text:c";
const TAB: &str = "text:tab";
const LINE_BREAK_ELEMENT: &str = "text:line-break";
const PARAGRAPH_STYLE: &str = "text:style-name";
const STYLE: &str = "style:style";
const STYLE_NAME: &str = "style:name";
const PARENT_STYLE: &str = "style:parent-style-name";
const TITLE: &str = "title";
const SKIPPED_INLINE: [&str; 6] = [
    "text:note",
    "office:annotation",
    "text:tracked-changes",
    "draw:frame",
    "draw:custom-shape",
    "text:bookmark-ref",
];
const HEADING_MARKERS: [&str; 2] = ["heading", "title"];
const CODE_MARKERS: [&str; 2] = ["preformatted", "source"];
const QUOTE_MARKERS: [&str; 2] = ["quotation", "quote"];
const CAPTION_MARKERS: [&str; 4] = ["caption", "illustration", "drawing", "figure"];
const FOOTNOTE_MARKERS: [&str; 2] = ["footnote", "endnote"];
const REFERENCE_MARKERS: [&str; 1] = ["bibliography"];
const ENCODED_SPACE: &str = "_20_";
const SPACE: char = ' ';
const TAB_CHARACTER: char = '\t';
const LINE_BREAK: char = '\n';

pub(crate) struct OdtDocument {
    pub(crate) title: Option<String>,
    pub(crate) segments: Vec<Segment>,
}

pub(crate) fn read_odt(bytes: Vec<u8>) -> Result<OdtDocument, FormatError> {
    let mut archive = Archive::open(bytes)?;
    let content = XmlDocument::parse(&archive.read_text(CONTENT_PART)?)?;
    let title = match archive.read_optional_text(META_PART)? {
        Some(meta) => XmlDocument::parse(&meta)?
            .find(&|element| element.local_name() == TITLE)
            .map(|element| normalize_whitespace(&element.text()))
            .filter(|title| !title.is_empty()),
        None => None,
    };
    let styles = automatic_parents(&content);
    let mut segments = Vec::new();
    if let Some(body) = content.find(&|element| element.is(TEXT_BODY)) {
        walk(body, BlockKind::Paragraph, &styles, &mut segments);
    }
    Ok(OdtDocument { title, segments })
}

fn automatic_parents(content: &XmlDocument) -> HashMap<String, String> {
    content
        .find(&|element| element.is(AUTOMATIC_STYLES))
        .map(|styles| {
            styles
                .elements()
                .filter(|style| style.is(STYLE))
                .filter_map(|style| {
                    Some((style.attribute(STYLE_NAME)?, style.attribute(PARENT_STYLE)?))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn walk(
    container: &Element,
    context: BlockKind,
    styles: &HashMap<String, String>,
    out: &mut Vec<Segment>,
) {
    for child in container.elements() {
        if child.is(HEADING) {
            push(BlockKind::Heading, inline_text(child), out);
        } else if child.is(PARAGRAPH) {
            let kind = paragraph_style(child, styles).unwrap_or(context);
            push(kind, inline_text(child), out);
        } else if child.is(LIST) || child.is(SECTION) {
            walk(child, context, styles, out);
        } else if child.is(LIST_ITEM) || child.is(LIST_HEADER) {
            walk(child, BlockKind::ListItem, styles, out);
        } else if child.is(TABLE) {
            out.extend(table(child));
        }
    }
}

fn push(kind: BlockKind, text: String, out: &mut Vec<Segment>) {
    let text = normalize_whitespace(&text);
    if !text.is_empty() {
        out.push(Segment {
            kind,
            text,
            target: Target::Fixed,
        });
    }
}

fn paragraph_style(paragraph: &Element, styles: &HashMap<String, String>) -> Option<BlockKind> {
    let name = paragraph.attribute(PARAGRAPH_STYLE)?;
    classify(&name).or_else(|| styles.get(&name).and_then(|parent| classify(parent)))
}

fn classify(style: &str) -> Option<BlockKind> {
    let name = style
        .replace(ENCODED_SPACE, &SPACE.to_string())
        .to_lowercase();
    let contains_any = |markers: &[&str]| markers.iter().any(|marker| name.contains(marker));
    if contains_any(&HEADING_MARKERS) {
        Some(BlockKind::Heading)
    } else if contains_any(&CODE_MARKERS) {
        Some(BlockKind::Code)
    } else if contains_any(&QUOTE_MARKERS) {
        Some(BlockKind::Quote)
    } else if contains_any(&CAPTION_MARKERS) {
        Some(BlockKind::Caption)
    } else if contains_any(&FOOTNOTE_MARKERS) {
        Some(BlockKind::Footnote)
    } else if contains_any(&REFERENCE_MARKERS) {
        Some(BlockKind::Reference)
    } else {
        None
    }
}

fn inline_text(element: &Element) -> String {
    let mut out = String::new();
    push_inline(&element.children, &mut out);
    out
}

fn push_inline(nodes: &[Node], out: &mut String) {
    for node in nodes {
        match node {
            Node::Element(element) if SKIPPED_INLINE.iter().any(|name| element.is(name)) => {}
            Node::Element(element) if element.is(SPACES) => {
                let count = element
                    .attribute(SPACE_COUNT)
                    .and_then(|count| count.parse::<usize>().ok())
                    .unwrap_or(1);
                out.extend(std::iter::repeat_n(SPACE, count));
            }
            Node::Element(element) if element.is(TAB) => out.push(TAB_CHARACTER),
            Node::Element(element) if element.is(LINE_BREAK_ELEMENT) => out.push(LINE_BREAK),
            Node::Element(element) => push_inline(&element.children, out),
            other => {
                if let Some(text) = other.character_data() {
                    out.push_str(&text);
                }
            }
        }
    }
}

fn table(table: &Element) -> Option<Segment> {
    let mut rows = Vec::new();
    let mut header_rows = 0;
    for child in table.elements() {
        if child.is(HEADER_ROWS) {
            for row in child.elements().filter(|row| row.is(ROW)) {
                rows.push(row_cells(row));
                header_rows += 1;
            }
        } else if child.is(ROW) {
            rows.push(row_cells(child));
        } else if ROW_GROUPS.iter().any(|name| child.is(name)) {
            rows.extend(child.elements().filter(|row| row.is(ROW)).map(row_cells));
        }
    }
    if rows.is_empty() {
        return None;
    }
    pad_rows(&mut rows, &empty_cell());
    Some(Segment {
        kind: BlockKind::Table,
        text: TableGrid { header_rows, rows }.to_json(),
        target: Target::Fixed,
    })
}

fn row_cells(row: &Element) -> Vec<TableCell> {
    row.elements()
        .filter(|cell| cell.is(CELL) || cell.is(COVERED_CELL))
        .map(|cell| {
            let text = cell
                .elements()
                .map(|paragraph| normalize_whitespace(&inline_text(paragraph)))
                .filter(|text| !text.is_empty())
                .collect::<Vec<_>>()
                .join(&LINE_BREAK.to_string());
            TableCell { text }
        })
        .collect()
}
