use std::collections::{BTreeMap, HashMap};

use iris_domain::document::BlockKind;
use iris_domain::language::LanguageCode;
use iris_domain::ports::{BlockTranslation, WriteError};
use iris_domain::table::{TableCell, TableGrid};

use crate::archive::Archive;
use crate::error::FormatError;
use crate::segment::{
    Segment, Target, TextSlot, empty_cell, locate_flow, normalize_whitespace, pad_rows,
    plan_replacements,
};
use crate::xml::{Element, Node, XmlDocument};

const DOCUMENT_PART: &str = "word/document.xml";
const STYLES_PART: &str = "word/styles.xml";
const CORE_PART: &str = "docProps/core.xml";
const BODY: &str = "w:body";
const PARAGRAPH: &str = "w:p";
const TABLE: &str = "w:tbl";
const ROW: &str = "w:tr";
const CELL: &str = "w:tc";
const STRUCTURED: &str = "w:sdt";
const STRUCTURED_CONTENT: &str = "w:sdtContent";
const CUSTOM_XML: &str = "w:customXml";
const RUN: &str = "w:r";
const TEXT: &str = "w:t";
const TAB: &str = "w:tab";
const BREAK: &str = "w:br";
const CARRIAGE_RETURN: &str = "w:cr";
const NO_BREAK_HYPHEN: &str = "w:noBreakHyphen";
const SOFT_HYPHEN: &str = "w:softHyphen";
const PARAGRAPH_PROPERTIES: &str = "w:pPr";
const RUN_PROPERTIES: &str = "w:rPr";
const PARAGRAPH_STYLE: &str = "w:pStyle";
const NUMBERING: &str = "w:numPr";
const OUTLINE_LEVEL: &str = "w:outlineLvl";
const ROW_PROPERTIES: &str = "w:trPr";
const TABLE_HEADER: &str = "w:tblHeader";
const VALUE: &str = "w:val";
const BREAK_TYPE: &str = "w:type";
const KEPT_BREAK_TYPES: [&str; 2] = ["page", "column"];
const MATH_PARAGRAPH: &str = "m:oMathPara";
const MATH: &str = "m:oMath";
const MATH_TEXT: &str = "m:t";
const STYLE: &str = "w:style";
const STYLE_ID: &str = "w:styleId";
const STYLE_NAME: &str = "w:name";
const BASED_ON: &str = "w:basedOn";
const DOC_DEFAULTS: &str = "w:docDefaults";
const RUN_DEFAULTS: &str = "w:rPrDefault";
const LANGUAGE: &str = "w:lang";
const SPACE: &str = "xml:space";
const PRESERVE: &str = "preserve";
const CORE_LANGUAGE: &str = "language";
const CORE_TITLE: &str = "title";
const RUN_CONTAINERS: [&str; 8] = [
    "w:hyperlink",
    "w:ins",
    "w:smartTag",
    "w:fldSimple",
    "w:sdt",
    "w:sdtContent",
    "w:customXml",
    "w:moveTo",
];
const MAX_HEADING_OUTLINE_LEVEL: u32 = 8;
const MAX_STYLE_DEPTH: usize = 8;
const HEADING_PREFIX: &str = "heading";
const TITLE_NAMES: [&str; 2] = ["title", "subtitle"];
const LIST_PREFIX: &str = "list";
const CAPTION_NAME: &str = "caption";
const QUOTE_MARKERS: [&str; 2] = ["quote", "block text"];
const CODE_MARKERS: [&str; 3] = ["code", "preformatted", "source"];
const FOOTNOTE_MARKERS: [&str; 2] = ["footnote", "endnote"];
const REFERENCE_MARKERS: [&str; 1] = ["bibliography"];
const LINE_BREAK: char = '\n';
const TAB_CHARACTER: char = '\t';
const HYPHEN: char = '-';

pub(crate) struct DocxDocument {
    pub(crate) title: Option<String>,
    pub(crate) segments: Vec<Segment>,
}

pub(crate) fn read_docx(bytes: Vec<u8>) -> Result<DocxDocument, FormatError> {
    let mut archive = Archive::open(bytes)?;
    let document = XmlDocument::parse(&archive.read_text(DOCUMENT_PART)?)?;
    let styles = StyleKinds::read(archive.read_optional_text(STYLES_PART)?.as_deref())?;
    let title = match archive.read_optional_text(CORE_PART)? {
        Some(core) => XmlDocument::parse(&core)?
            .find(&|element| element.local_name() == CORE_TITLE)
            .map(|element| normalize_whitespace(&element.text()))
            .filter(|title| !title.is_empty()),
        None => None,
    };
    Ok(DocxDocument {
        title,
        segments: segment_body(&document, &styles),
    })
}

pub(crate) fn write_docx(
    bytes: Vec<u8>,
    target: &LanguageCode,
    translations: &[BlockTranslation],
) -> Result<Vec<u8>, WriteError> {
    let mut archive = Archive::open(bytes)?;
    let mut document = XmlDocument::parse(&archive.read_text(DOCUMENT_PART)?)?;
    let styles_source = archive.read_optional_text(STYLES_PART)?;
    let styles = StyleKinds::read(styles_source.as_deref())?;
    let segments = segment_body(&document, &styles);
    let located = locate_flow(&segments, translations)?;
    let plan = plan_replacements(&segments, &located)?;
    for (slot, text) in plan.iter().rev() {
        if let Some(paragraph) = document.element_mut(&slot.path) {
            replace_paragraph_text(paragraph, text, target.as_str())?;
        }
    }
    let mut replacements = BTreeMap::new();
    replacements.insert(DOCUMENT_PART.to_owned(), document.serialize()?);
    if let Some(source) = styles_source {
        let mut styles = XmlDocument::parse(&source)?;
        set_default_language(&mut styles, target.as_str())?;
        replacements.insert(STYLES_PART.to_owned(), styles.serialize()?);
    }
    if let Some(core) = archive.read_optional_text(CORE_PART)? {
        let mut core = XmlDocument::parse(&core)?;
        if let Some(path) = core.find_path(&|element| element.local_name() == CORE_LANGUAGE) {
            if let Some(language) = core.element_mut(&path) {
                language.replace_text(target.as_str());
            }
            replacements.insert(CORE_PART.to_owned(), core.serialize()?);
        }
    }
    Ok(archive.rewrite(&replacements)?)
}

struct StyleKinds(HashMap<String, BlockKind>);

impl StyleKinds {
    fn read(source: Option<&str>) -> Result<StyleKinds, FormatError> {
        let Some(source) = source else {
            return Ok(StyleKinds(HashMap::new()));
        };
        let document = XmlDocument::parse(source)?;
        let mut declared: HashMap<String, (String, Option<String>)> = HashMap::new();
        if let Some(root) = document.nodes.iter().find_map(Node::as_element) {
            for style in root.elements().filter(|element| element.is(STYLE)) {
                let Some(id) = style.attribute(STYLE_ID) else {
                    continue;
                };
                let name = style
                    .child(STYLE_NAME)
                    .and_then(|name| name.attribute(VALUE))
                    .unwrap_or_default();
                let based_on = style.child(BASED_ON).and_then(|base| base.attribute(VALUE));
                declared.insert(id, (name, based_on));
            }
        }
        let kinds = declared
            .keys()
            .map(|id| (id.clone(), resolve_style(id, &declared)))
            .collect();
        Ok(StyleKinds(kinds))
    }

    fn kind(&self, id: &str) -> BlockKind {
        self.0
            .get(id)
            .copied()
            .unwrap_or_else(|| classify_style(id))
    }
}

fn resolve_style(id: &str, declared: &HashMap<String, (String, Option<String>)>) -> BlockKind {
    let mut current = Some(id.to_owned());
    for _ in 0..MAX_STYLE_DEPTH {
        let Some(style) = current.take() else {
            break;
        };
        let Some((name, based_on)) = declared.get(&style) else {
            return classify_style(&style);
        };
        let kind = match classify_style(name) {
            BlockKind::Paragraph => classify_style(&style),
            kind => kind,
        };
        if kind != BlockKind::Paragraph {
            return kind;
        }
        current = based_on.clone();
    }
    BlockKind::Paragraph
}

fn classify_style(name: &str) -> BlockKind {
    let name = name.to_lowercase();
    let contains_any = |markers: &[&str]| markers.iter().any(|marker| name.contains(marker));
    if name.starts_with(HEADING_PREFIX) || TITLE_NAMES.contains(&name.as_str()) {
        BlockKind::Heading
    } else if name.starts_with(LIST_PREFIX) {
        BlockKind::ListItem
    } else if name == CAPTION_NAME {
        BlockKind::Caption
    } else if contains_any(&QUOTE_MARKERS) {
        BlockKind::Quote
    } else if contains_any(&CODE_MARKERS) {
        BlockKind::Code
    } else if contains_any(&FOOTNOTE_MARKERS) {
        BlockKind::Footnote
    } else if contains_any(&REFERENCE_MARKERS) {
        BlockKind::Reference
    } else {
        BlockKind::Paragraph
    }
}

fn segment_body(document: &XmlDocument, styles: &StyleKinds) -> Vec<Segment> {
    let mut segments = Vec::new();
    let Some(mut path) = document.find_path(&|element| element.is(BODY)) else {
        return segments;
    };
    if let Some(body) = document.element(&path) {
        walk_blocks(body, &mut path, styles, &mut segments);
    }
    segments
}

fn walk_blocks(
    container: &Element,
    path: &mut Vec<usize>,
    styles: &StyleKinds,
    out: &mut Vec<Segment>,
) {
    for (index, child) in container.children.iter().enumerate() {
        let Some(child) = child.as_element() else {
            continue;
        };
        path.push(index);
        if child.is(PARAGRAPH) {
            out.extend(paragraph_segment(child, path, styles));
        } else if child.is(TABLE) {
            out.extend(table_segment(child, path));
        } else if child.is(STRUCTURED) || child.is(STRUCTURED_CONTENT) || child.is(CUSTOM_XML) {
            walk_blocks(child, path, styles, out);
        }
        path.pop();
    }
}

fn paragraph_segment(paragraph: &Element, path: &[usize], styles: &StyleKinds) -> Option<Segment> {
    let text = paragraph_text(paragraph);
    let text = text.trim();
    if !text.is_empty() {
        return Some(Segment::text(
            paragraph_kind(paragraph, styles),
            text.to_owned(),
            paragraph_slot(paragraph, path),
        ));
    }
    let formula = math_text(paragraph);
    (!formula.trim().is_empty()).then(|| Segment {
        kind: BlockKind::Formula,
        text: formula.trim().to_owned(),
        target: Target::Fixed,
    })
}

fn paragraph_slot(paragraph: &Element, path: &[usize]) -> TextSlot {
    TextSlot {
        path: path.to_vec(),
        range: 0..paragraph.children.len(),
    }
}

fn paragraph_kind(paragraph: &Element, styles: &StyleKinds) -> BlockKind {
    let properties = paragraph.child(PARAGRAPH_PROPERTIES);
    let styled = properties
        .and_then(|properties| properties.child(PARAGRAPH_STYLE))
        .and_then(|style| style.attribute(VALUE))
        .map(|style| styles.kind(&style))
        .unwrap_or(BlockKind::Paragraph);
    if styled != BlockKind::Paragraph {
        return styled;
    }
    let Some(properties) = properties else {
        return BlockKind::Paragraph;
    };
    let outline = properties
        .child(OUTLINE_LEVEL)
        .and_then(|level| level.attribute(VALUE))
        .and_then(|level| level.parse::<u32>().ok());
    if properties.child(NUMBERING).is_some() {
        BlockKind::ListItem
    } else if outline.is_some_and(|level| level <= MAX_HEADING_OUTLINE_LEVEL) {
        BlockKind::Heading
    } else {
        BlockKind::Paragraph
    }
}

fn paragraph_text(paragraph: &Element) -> String {
    let mut out = String::new();
    push_run_text(&paragraph.children, &mut out);
    out
}

fn push_run_text(nodes: &[Node], out: &mut String) {
    for element in nodes.iter().filter_map(Node::as_element) {
        if element.is(RUN) {
            for child in element.elements() {
                if child.is(TEXT) {
                    out.push_str(&child.text());
                } else if child.is(TAB) {
                    out.push(TAB_CHARACTER);
                } else if child.is(NO_BREAK_HYPHEN) {
                    out.push(HYPHEN);
                } else if is_line_break(child) {
                    out.push(LINE_BREAK);
                }
            }
        } else if is_run_container(element) {
            push_run_text(&element.children, out);
        }
    }
}

fn is_run_container(element: &Element) -> bool {
    RUN_CONTAINERS.iter().any(|name| element.is(name))
}

fn is_line_break(element: &Element) -> bool {
    element.is(CARRIAGE_RETURN)
        || (element.is(BREAK)
            && !element
                .attribute(BREAK_TYPE)
                .is_some_and(|kind| KEPT_BREAK_TYPES.contains(&kind.as_str())))
}

fn is_text_child(node: &Node) -> bool {
    node.as_element().is_some_and(|element| {
        element.is(TEXT)
            || element.is(TAB)
            || element.is(NO_BREAK_HYPHEN)
            || element.is(SOFT_HYPHEN)
            || is_line_break(element)
    })
}

fn math_text(paragraph: &Element) -> String {
    let mut out = String::new();
    for element in paragraph.elements() {
        if element.is(MATH_PARAGRAPH) || element.is(MATH) {
            push_math(element, &mut out);
        }
    }
    out
}

fn push_math(element: &Element, out: &mut String) {
    for child in element.elements() {
        if child.is(MATH_TEXT) {
            out.push_str(&child.text());
        } else {
            push_math(child, out);
        }
    }
}

fn table_segment(table: &Element, path: &mut Vec<usize>) -> Option<Segment> {
    let mut rows = Vec::new();
    let mut slots = Vec::new();
    let mut header_rows = 0;
    let mut counting_header = true;
    for (row_index, row) in table.children.iter().enumerate() {
        let Some(row) = row.as_element().filter(|row| row.is(ROW)) else {
            continue;
        };
        path.push(row_index);
        let is_header = row
            .child(ROW_PROPERTIES)
            .is_some_and(|properties| properties.child(TABLE_HEADER).is_some());
        counting_header &= is_header;
        header_rows += usize::from(counting_header);
        let mut cells = Vec::new();
        let mut cell_slots = Vec::new();
        for (cell_index, cell) in row.children.iter().enumerate() {
            let Some(cell) = cell.as_element().filter(|cell| cell.is(CELL)) else {
                continue;
            };
            path.push(cell_index);
            let mut paragraphs = Vec::new();
            collect_cell_paragraphs(cell, path, &mut paragraphs);
            let text = paragraphs
                .iter()
                .map(|(_, text)| text.as_str())
                .collect::<Vec<_>>()
                .join(&LINE_BREAK.to_string());
            cells.push(TableCell { text });
            cell_slots.push(paragraphs.into_iter().map(|(slot, _)| slot).collect());
            path.pop();
        }
        rows.push(cells);
        slots.push(cell_slots);
        path.pop();
    }
    if rows.is_empty() {
        return None;
    }
    pad_rows(&mut rows, &empty_cell());
    pad_rows(&mut slots, &Vec::new());
    Some(Segment::table(&TableGrid { header_rows, rows }, slots))
}

fn collect_cell_paragraphs(
    element: &Element,
    path: &mut Vec<usize>,
    out: &mut Vec<(TextSlot, String)>,
) {
    for (index, child) in element.children.iter().enumerate() {
        let Some(child) = child.as_element() else {
            continue;
        };
        path.push(index);
        if child.is(PARAGRAPH) {
            let text = paragraph_text(child);
            let text = text.trim();
            if !text.is_empty() {
                out.push((paragraph_slot(child, path), text.to_owned()));
            }
        } else if [TABLE, ROW, CELL, STRUCTURED, STRUCTURED_CONTENT, CUSTOM_XML]
            .iter()
            .any(|name| child.is(name))
        {
            collect_cell_paragraphs(child, path, out);
        }
        path.pop();
    }
}

fn replace_paragraph_text(
    paragraph: &mut Element,
    text: &str,
    language: &str,
) -> Result<(), FormatError> {
    let target = first_text_run(&paragraph.children);
    let insert_at = target
        .as_deref()
        .and_then(|path| descend(paragraph, path))
        .and_then(|run| run.children.iter().position(is_text_child));
    strip_run_text(&mut paragraph.children);
    let replacement = text_nodes(text);
    match (target, insert_at) {
        (Some(path), Some(insert_at)) => {
            if let Some(run) = descend_mut(paragraph, &path) {
                set_run_language(run, language)?;
                run.children.splice(insert_at..insert_at, replacement);
            }
        }
        _ => {
            if !replacement.is_empty() {
                let mut run = Element::new(RUN);
                run.children = replacement;
                paragraph.children.push(Node::Element(run));
                paragraph.self_closing = false;
            }
        }
    }
    prune_empty_runs(&mut paragraph.children);
    Ok(())
}

fn text_nodes(text: &str) -> Vec<Node> {
    let mut nodes = Vec::new();
    for (line_index, line) in text.split(LINE_BREAK).enumerate() {
        if line_index > 0 {
            nodes.push(Node::Element(Element::empty(BREAK)));
        }
        for (part_index, part) in line.split(TAB_CHARACTER).enumerate() {
            if part_index > 0 {
                nodes.push(Node::Element(Element::empty(TAB)));
            }
            if !part.is_empty() {
                nodes.push(Node::Element(
                    Element::new(TEXT)
                        .with_attribute(SPACE, PRESERVE)
                        .with_child(Node::text(part)),
                ));
            }
        }
    }
    nodes
}

fn first_text_run(nodes: &[Node]) -> Option<Vec<usize>> {
    let direct = nodes.iter().position(|node| {
        node.as_element()
            .is_some_and(|element| element.is(RUN) && element.children.iter().any(is_text_child))
    });
    if let Some(index) = direct {
        return Some(vec![index]);
    }
    nodes.iter().enumerate().find_map(|(index, node)| {
        let element = node
            .as_element()
            .filter(|element| is_run_container(element))?;
        let mut rest = first_text_run(&element.children)?;
        rest.insert(0, index);
        Some(rest)
    })
}

fn descend<'a>(element: &'a Element, path: &[usize]) -> Option<&'a Element> {
    path.iter().try_fold(element, |current, index| {
        current.children.get(*index)?.as_element()
    })
}

fn descend_mut<'a>(element: &'a mut Element, path: &[usize]) -> Option<&'a mut Element> {
    path.iter().try_fold(element, |current, index| {
        current.children.get_mut(*index)?.as_element_mut()
    })
}

fn strip_run_text(nodes: &mut [Node]) {
    for element in nodes.iter_mut().filter_map(Node::as_element_mut) {
        if element.is(RUN) {
            element.children.retain(|child| !is_text_child(child));
        } else if is_run_container(element) {
            strip_run_text(&mut element.children);
        }
    }
}

fn prune_empty_runs(nodes: &mut Vec<Node>) {
    nodes.retain(|node| {
        node.as_element().is_none_or(|element| {
            !element.is(RUN) || element.elements().any(|child| !child.is(RUN_PROPERTIES))
        })
    });
    for element in nodes.iter_mut().filter_map(Node::as_element_mut) {
        if is_run_container(element) {
            prune_empty_runs(&mut element.children);
        }
    }
}

fn set_run_language(run: &mut Element, language: &str) -> Result<(), FormatError> {
    if let Some(tag) = run
        .child_mut(RUN_PROPERTIES)
        .and_then(|properties| properties.child_mut(LANGUAGE))
    {
        tag.set_attribute(VALUE, language)?;
    }
    Ok(())
}

fn set_default_language(styles: &mut XmlDocument, language: &str) -> Result<(), FormatError> {
    let Some(path) = styles.find_path(&|element| element.is(DOC_DEFAULTS)) else {
        return Ok(());
    };
    let properties = styles
        .element_mut(&path)
        .and_then(|defaults| defaults.child_mut(RUN_DEFAULTS))
        .and_then(|defaults| defaults.child_mut(RUN_PROPERTIES));
    let Some(properties) = properties else {
        return Ok(());
    };
    match properties.child_mut(LANGUAGE) {
        Some(tag) => tag.set_attribute(VALUE, language)?,
        None => {
            properties.children.push(Node::Element(
                Element::empty(LANGUAGE).with_attribute(VALUE, language),
            ));
            properties.self_closing = false;
        }
    }
    Ok(())
}
