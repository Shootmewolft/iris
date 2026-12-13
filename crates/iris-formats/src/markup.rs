use iris_domain::document::BlockKind;
use iris_domain::table::{TableCell, TableGrid};

use crate::error::FormatError;
use crate::segment::{Segment, Target, TextSlot, empty_cell, normalize_whitespace, pad_rows};
use crate::xml::{Element, Node, XmlDocument};

const BODY: &str = "body";
const TITLE: &str = "title";
const HTML: &str = "html";
const TABLE: &str = "table";
const ROW: &str = "tr";
const HEADER_CELL: &str = "th";
const DATA_CELL: &str = "td";
const TABLE_HEAD: &str = "thead";
const TABLE_GROUPS: [&str; 3] = ["thead", "tbody", "tfoot"];
const TABLE_CAPTION: &str = "caption";
const PREFORMATTED: &str = "pre";
const IMAGE: &str = "img";
const ALT: &str = "alt";
const SOURCE: &str = "src";
const LINE_BREAK_ELEMENT: &str = "br";
const MATH: &str = "math";
const MATH_ALT_TEXT: &str = "alttext";
const HEADINGS: [&str; 6] = ["h1", "h2", "h3", "h4", "h5", "h6"];
const PARAGRAPH: &str = "p";
const FIGURE_CAPTION: &str = "figcaption";
const LIST_ITEM: &str = "li";
const BLOCK_QUOTE: &str = "blockquote";
const ASIDE: &str = "aside";
const EPUB_TYPE: &str = "epub:type";
const ROLE: &str = "role";
const FOOTNOTE_MARKERS: [&str; 4] = ["footnote", "endnote", "rearnote", "doc-footnote"];
const NOTE_REFERENCE_MARKERS: [&str; 2] = ["noteref", "doc-noteref"];
const SEMANTIC_ATTRIBUTES: [&str; 2] = [EPUB_TYPE, ROLE];
const LANG: &str = "lang";
const XML_LANG: &str = "xml:lang";
const CONTAINERS: [&str; 22] = [
    "body",
    "div",
    "section",
    "article",
    "main",
    "header",
    "footer",
    "aside",
    "nav",
    "figure",
    "blockquote",
    "ul",
    "ol",
    "li",
    "dl",
    "dt",
    "dd",
    "details",
    "summary",
    "address",
    "hgroup",
    "center",
];
const RULE: &str = "hr";
const ALWAYS_SKIPPED: [&str; 13] = [
    "head", "script", "style", "noscript", "template", "iframe", "object", "embed", "svg",
    "canvas", "form", "button", "select",
];
const LINE_BREAK: char = '\n';
const SPACE: char = ' ';

pub(crate) struct MarkupProfile {
    pub(crate) skipped: &'static [&'static str],
    pub(crate) preferred_roots: &'static [&'static str],
    pub(crate) footnotes: bool,
}

pub(crate) const BOOK_PROFILE: MarkupProfile = MarkupProfile {
    skipped: &["nav"],
    preferred_roots: &[],
    footnotes: true,
};

pub(crate) const PAGE_PROFILE: MarkupProfile = MarkupProfile {
    skipped: &["nav", "footer", "aside"],
    preferred_roots: &["main", "article"],
    footnotes: false,
};

impl MarkupProfile {
    fn skips(&self, element: &Element) -> bool {
        let name = element.local_name();
        ALWAYS_SKIPPED.contains(&name.as_str())
            || self.skipped.contains(&name.as_str())
            || has_marker(element, &NOTE_REFERENCE_MARKERS)
    }
}

pub(crate) fn segment_markup(document: &XmlDocument, profile: &MarkupProfile) -> Vec<Segment> {
    let mut segments = Vec::new();
    let Some(mut root) = document.find_path(&|element| element.local_name() == BODY) else {
        return segments;
    };
    for preferred in profile.preferred_roots {
        let found = document
            .element(&root)
            .and_then(|body| find_relative(body, preferred));
        if let Some(relative) = found {
            root.extend(relative);
            break;
        }
    }
    if let Some(element) = document.element(&root) {
        let walker = Walker { profile };
        walker.container(element, &mut root, BlockKind::Paragraph, &mut segments);
    }
    segments
}

pub(crate) fn markup_title(document: &XmlDocument) -> Option<String> {
    document
        .find(&|element| element.local_name() == TITLE)
        .map(|element| normalize_whitespace(&element.text()))
        .filter(|title| !title.is_empty())
}

pub(crate) fn set_markup_language(
    document: &mut XmlDocument,
    language: &str,
) -> Result<(), FormatError> {
    let Some(path) = document.find_path(&|element| element.local_name() == HTML) else {
        return Ok(());
    };
    if let Some(root) = document.element_mut(&path) {
        root.set_attribute(LANG, language)?;
        root.set_attribute(XML_LANG, language)?;
    }
    Ok(())
}

pub(crate) fn replace_markup_range(
    document: &mut XmlDocument,
    slot: &TextSlot,
    text: &str,
    profile: &MarkupProfile,
) {
    let Some(parent) = document.element_mut(&slot.path) else {
        return;
    };
    let end = slot.range.end.min(parent.children.len());
    let start = slot.range.start.min(end);
    let removed: Vec<Node> = parent.children.drain(start..end).collect();
    let mut kept = Vec::with_capacity(removed.len() + 1);
    let mut inserted = false;
    for node in removed {
        if carries_text(&node, profile) {
            if !inserted {
                kept.push(Node::text(text));
                inserted = true;
            }
        } else {
            kept.push(node);
        }
    }
    if !inserted {
        kept.insert(0, Node::text(text));
    }
    parent.self_closing = false;
    parent.children.splice(start..start, kept);
}

fn carries_text(node: &Node, profile: &MarkupProfile) -> bool {
    match node {
        Node::Element(element) => {
            !profile.skips(element) && !visible_text(&element.children, profile).trim().is_empty()
        }
        Node::Other(_) => false,
        other => other.character_data().is_some(),
    }
}

fn find_relative(element: &Element, name: &str) -> Option<Vec<usize>> {
    for (index, child) in element.children.iter().enumerate() {
        let Node::Element(child) = child else {
            continue;
        };
        if child.local_name() == name {
            return Some(vec![index]);
        }
        if let Some(mut rest) = find_relative(child, name) {
            rest.insert(0, index);
            return Some(rest);
        }
    }
    None
}

struct Walker<'a> {
    profile: &'a MarkupProfile,
}

impl Walker<'_> {
    fn container(
        &self,
        element: &Element,
        path: &mut Vec<usize>,
        context: BlockKind,
        out: &mut Vec<Segment>,
    ) {
        let mut run_start: Option<usize> = None;
        for (index, child) in element.children.iter().enumerate() {
            let block = match child {
                Node::Element(child) if !self.profile.skips(child) && is_block(child) => child,
                _ => {
                    run_start.get_or_insert(index);
                    continue;
                }
            };
            if let Some(start) = run_start.take() {
                self.flush(element, path, start..index, context, out);
            }
            path.push(index);
            self.block(block, path, context, out);
            path.pop();
        }
        if let Some(start) = run_start {
            self.flush(element, path, start..element.children.len(), context, out);
        }
    }

    fn flush(
        &self,
        element: &Element,
        path: &[usize],
        range: std::ops::Range<usize>,
        kind: BlockKind,
        out: &mut Vec<Segment>,
    ) {
        let nodes = element.children.get(range.clone()).unwrap_or_default();
        let text = normalize_whitespace(&visible_text(nodes, self.profile));
        if !text.is_empty() {
            out.push(Segment::text(
                kind,
                text,
                TextSlot {
                    path: path.to_vec(),
                    range,
                },
            ));
        }
    }

    fn block(
        &self,
        element: &Element,
        path: &mut Vec<usize>,
        context: BlockKind,
        out: &mut Vec<Segment>,
    ) {
        let name = element.local_name();
        match name.as_str() {
            heading if HEADINGS.contains(&heading) => {
                self.leaf(element, path, BlockKind::Heading, out);
            }
            PARAGRAPH => self.leaf(element, path, context, out),
            FIGURE_CAPTION | TABLE_CAPTION => self.leaf(element, path, BlockKind::Caption, out),
            PREFORMATTED => self.preformatted(element, path, out),
            TABLE => self.table(element, path, out),
            MATH => {
                let text = element
                    .attribute(MATH_ALT_TEXT)
                    .unwrap_or_else(|| normalize_whitespace(&element.text()));
                push_fixed(BlockKind::Formula, text, out);
            }
            IMAGE => {
                let alt = normalize_whitespace(&element.attribute(ALT).unwrap_or_default());
                match element.attribute(SOURCE) {
                    Some(source) if !alt.is_empty() => out.push(Segment {
                        kind: BlockKind::Figure,
                        text: alt,
                        target: Target::Image(source),
                    }),
                    _ => push_fixed(BlockKind::Figure, alt, out),
                }
            }
            RULE => {}
            other => {
                let inner = self.container_kind(element, other, context);
                self.container(element, path, inner, out);
            }
        }
    }

    fn container_kind(&self, element: &Element, name: &str, context: BlockKind) -> BlockKind {
        if name == LIST_ITEM {
            BlockKind::ListItem
        } else if name == BLOCK_QUOTE {
            BlockKind::Quote
        } else if self.profile.footnotes && is_footnote(element, name) {
            BlockKind::Footnote
        } else {
            context
        }
    }

    fn leaf(&self, element: &Element, path: &[usize], kind: BlockKind, out: &mut Vec<Segment>) {
        let text = normalize_whitespace(&visible_text(&element.children, self.profile));
        if !text.is_empty() {
            out.push(Segment::text(
                kind,
                text,
                TextSlot {
                    path: path.to_vec(),
                    range: 0..element.children.len(),
                },
            ));
        }
    }

    fn preformatted(&self, element: &Element, path: &[usize], out: &mut Vec<Segment>) {
        let raw = visible_text(&element.children, self.profile);
        let text = raw.trim_matches(LINE_BREAK).trim_end().to_owned();
        if !text.trim().is_empty() {
            out.push(Segment::text(
                BlockKind::Code,
                text,
                TextSlot {
                    path: path.to_vec(),
                    range: 0..element.children.len(),
                },
            ));
        }
    }

    fn table(&self, element: &Element, path: &mut Vec<usize>, out: &mut Vec<Segment>) {
        let mut rows: Vec<Vec<TableCell>> = Vec::new();
        let mut slots: Vec<Vec<Vec<TextSlot>>> = Vec::new();
        let mut header_rows = 0;
        let mut counting_header = true;
        for (index, child) in element.children.iter().enumerate() {
            let Node::Element(child) = child else {
                continue;
            };
            let name = child.local_name();
            path.push(index);
            if name == TABLE_CAPTION {
                self.leaf(child, path, BlockKind::Caption, out);
            } else if name == ROW {
                let header = self.row(child, path, &mut rows, &mut slots);
                counting_header &= header;
                header_rows += usize::from(counting_header);
            } else if TABLE_GROUPS.contains(&name.as_str()) {
                let in_head = name == TABLE_HEAD;
                for (row_index, row) in child.children.iter().enumerate() {
                    let Some(row) = row.as_element().filter(|row| row.local_name() == ROW) else {
                        continue;
                    };
                    path.push(row_index);
                    let header = self.row(row, path, &mut rows, &mut slots) || in_head;
                    counting_header &= header;
                    header_rows += usize::from(counting_header);
                    path.pop();
                }
            }
            path.pop();
        }
        if rows.is_empty() {
            return;
        }
        pad_rows(&mut rows, &empty_cell());
        pad_rows(&mut slots, &Vec::new());
        let grid = TableGrid { header_rows, rows };
        out.push(Segment::table(&grid, slots));
    }

    fn row(
        &self,
        row: &Element,
        path: &mut Vec<usize>,
        rows: &mut Vec<Vec<TableCell>>,
        slots: &mut Vec<Vec<Vec<TextSlot>>>,
    ) -> bool {
        let mut cells = Vec::new();
        let mut cell_slots = Vec::new();
        let mut all_header = true;
        for (index, cell) in row.children.iter().enumerate() {
            let Some(cell) = cell.as_element() else {
                continue;
            };
            let name = cell.local_name();
            if name != HEADER_CELL && name != DATA_CELL {
                continue;
            }
            all_header &= name == HEADER_CELL;
            path.push(index);
            cells.push(TableCell {
                text: normalize_whitespace(&visible_text(&cell.children, self.profile)),
            });
            cell_slots.push(vec![TextSlot {
                path: path.clone(),
                range: 0..cell.children.len(),
            }]);
            path.pop();
        }
        let header = all_header && !cells.is_empty();
        rows.push(cells);
        slots.push(cell_slots);
        header
    }
}

fn push_fixed(kind: BlockKind, text: String, out: &mut Vec<Segment>) {
    if !text.trim().is_empty() {
        out.push(Segment {
            kind,
            text,
            target: Target::Fixed,
        });
    }
}

fn is_block(element: &Element) -> bool {
    let name = element.local_name();
    let name = name.as_str();
    HEADINGS.contains(&name)
        || CONTAINERS.contains(&name)
        || [
            PARAGRAPH,
            FIGURE_CAPTION,
            PREFORMATTED,
            TABLE,
            MATH,
            RULE,
            TABLE_CAPTION,
        ]
        .contains(&name)
        || (name == IMAGE && element.attribute(ALT).is_some())
}

fn has_marker(element: &Element, markers: &[&str]) -> bool {
    SEMANTIC_ATTRIBUTES.iter().any(|attribute| {
        element.attribute(attribute).is_some_and(|value| {
            value
                .split_whitespace()
                .any(|token| markers.contains(&token))
        })
    })
}

fn is_footnote(element: &Element, name: &str) -> bool {
    has_marker(element, &FOOTNOTE_MARKERS)
        || (name == ASIDE && element.attribute(EPUB_TYPE).is_some())
}

fn visible_text(nodes: &[Node], profile: &MarkupProfile) -> String {
    let mut out = String::new();
    push_visible(nodes, profile, &mut out);
    out
}

fn push_visible(nodes: &[Node], profile: &MarkupProfile, out: &mut String) {
    for node in nodes {
        match node {
            Node::Element(element) if profile.skips(element) => {}
            Node::Element(element) if element.local_name() == LINE_BREAK_ELEMENT => {
                out.push(LINE_BREAK);
            }
            Node::Element(element) => {
                push_visible(&element.children, profile, out);
                if is_block(element) {
                    out.push(SPACE);
                }
            }
            other => {
                if let Some(text) = other.character_data() {
                    out.push_str(&text);
                }
            }
        }
    }
}
