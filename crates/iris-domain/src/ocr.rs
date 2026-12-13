use crate::document::{BlockKind, Rect};
use crate::library::ExtractedBlock;

pub const MIN_WORD_CONFIDENCE: f32 = 0.5;
pub const SCANNED_PAGE_MAX_TEXT_CHARS: usize = 32;
pub const SCANNED_IMAGE_MIN_PAGE_COVERAGE: f32 = 0.5;
pub const DEFAULT_OCR_FLAG_BELOW: f32 = 0.70;

const PARAGRAPH_GAP_RATIO: f32 = 0.7;
const PARAGRAPH_INDENT_RATIO: f32 = 1.0;
const HEADING_HEIGHT_RATIO: f32 = 1.4;
const HEADING_MAX_LINES: usize = 2;
const SPANNING_LINE_MIN_SHARE: f32 = 0.6;
const COLUMN_LAYOUT_MIN_NARROW_SHARE: f32 = 0.5;
const MIN_COLUMN_LINES: usize = 3;
const MIN_GUTTER_RATIO: f32 = 1.0;
const LINE_BREAK_HYPHEN: char = '-';
const WORD_SEPARATOR: &str = " ";
const LINE_SEPARATOR: &str = "\n";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PixelRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl PixelRect {
    pub fn right(&self) -> f32 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.height
    }

    pub fn union(&self, other: &PixelRect) -> PixelRect {
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);
        PixelRect {
            x,
            y,
            width: self.right().max(other.right()) - x,
            height: self.bottom().max(other.bottom()) - y,
        }
    }

    fn center_x(&self) -> f32 {
        self.x + self.width / 2.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct OcrWord {
    pub text: String,
    pub bounds: PixelRect,
    pub confidence: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OcrLine {
    pub words: Vec<OcrWord>,
}

impl OcrLine {
    pub fn text(&self) -> String {
        join_words(self.words.iter())
    }

    pub fn bounds(&self) -> Option<PixelRect> {
        union_all(self.words.iter().map(|word| word.bounds))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageSize {
    pub width_px: u32,
    pub height_px: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageSize {
    pub width_pt: f32,
    pub height_pt: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OcrEngineKind {
    Ocrs,
    Tesseract,
}

impl OcrEngineKind {
    pub const ALL: [Self; 2] = [Self::Ocrs, Self::Tesseract];

    pub fn slot(self) -> u32 {
        match self {
            Self::Ocrs => 1,
            Self::Tesseract => 2,
        }
    }

    pub fn slots() -> u32 {
        Self::ALL.len() as u32 + 1
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct OcrPage {
    pub image: ImageSize,
    pub lines: Vec<OcrLine>,
}

impl OcrPage {
    pub fn text(&self) -> String {
        self.lines
            .iter()
            .map(OcrLine::text)
            .collect::<Vec<_>>()
            .join(LINE_SEPARATOR)
    }
}

pub fn is_scanned_page(blocks: &[ExtractedBlock], page: PageSize) -> bool {
    let text_chars: usize = blocks
        .iter()
        .filter(|block| block.kind != BlockKind::Figure)
        .map(|block| block.text.chars().filter(|c| c.is_alphanumeric()).count())
        .sum();
    if text_chars >= SCANNED_PAGE_MAX_TEXT_CHARS {
        return false;
    }
    let mut figures = blocks
        .iter()
        .filter(|block| block.kind == BlockKind::Figure)
        .peekable();
    if figures.peek().is_none() {
        return true;
    }
    let page_area = page.width_pt * page.height_pt;
    page_area > 0.0
        && figures.any(|figure| {
            figure.rect.is_some_and(|rect| {
                rect.width * rect.height >= page_area * SCANNED_IMAGE_MIN_PAGE_COVERAGE
            })
        })
}

pub fn ocr_blocks(lines: &[OcrLine], page: PageSize, image: ImageSize) -> Vec<ExtractedBlock> {
    if image.width_px == 0 || image.height_px == 0 {
        return Vec::new();
    }
    let rows: Vec<Row> = lines.iter().filter_map(Row::from_line).collect();
    let Some(body_height) = median(rows.iter().map(|row| row.bounds.height).collect()) else {
        return Vec::new();
    };
    let scale = Scale::new(page, image);
    reading_segments(rows, body_height)
        .into_iter()
        .flat_map(|segment| paragraphs(segment, body_height))
        .map(|paragraph| paragraph.into_block(body_height, scale))
        .collect()
}

#[derive(Debug, Clone)]
struct Row {
    text: String,
    bounds: PixelRect,
    confidence_sum: f32,
    word_count: usize,
}

impl Row {
    fn from_line(line: &OcrLine) -> Option<Row> {
        let kept: Vec<&OcrWord> = line
            .words
            .iter()
            .filter(|word| word.confidence >= MIN_WORD_CONFIDENCE && !word.text.trim().is_empty())
            .collect();
        if !kept
            .iter()
            .any(|word| word.text.chars().any(char::is_alphanumeric))
        {
            return None;
        }
        let bounds = union_all(kept.iter().map(|word| word.bounds))?;
        Some(Row {
            confidence_sum: kept.iter().map(|word| word.confidence).sum(),
            word_count: kept.len(),
            text: join_words(kept.into_iter()),
            bounds,
        })
    }
}

#[derive(Debug, Clone, Copy)]
struct Scale {
    x: f32,
    y: f32,
}

impl Scale {
    fn new(page: PageSize, image: ImageSize) -> Scale {
        Scale {
            x: page.width_pt / image.width_px as f32,
            y: page.height_pt / image.height_px as f32,
        }
    }

    fn to_points(self, bounds: PixelRect) -> Rect {
        Rect {
            x: bounds.x * self.x,
            y: bounds.y * self.y,
            width: bounds.width * self.x,
            height: bounds.height * self.y,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Gutter {
    start: f32,
    end: f32,
}

fn reading_segments(mut rows: Vec<Row>, body_height: f32) -> Vec<Vec<Row>> {
    rows.sort_by(|a, b| a.bounds.y.total_cmp(&b.bounds.y));
    let gutters = find_gutters(&rows, body_height);
    if gutters.is_empty() {
        return vec![rows];
    }
    let mut segments = Vec::new();
    let mut columns: Vec<Vec<Row>> = vec![Vec::new(); gutters.len() + 1];
    let mut spanning: Vec<Row> = Vec::new();
    for row in rows {
        if crosses_any(&row.bounds, &gutters) {
            flush_columns(&mut columns, &mut segments);
            spanning.push(row);
        } else {
            if !spanning.is_empty() {
                segments.push(std::mem::take(&mut spanning));
            }
            let column = column_index(&row.bounds, &gutters);
            columns[column].push(row);
        }
    }
    if !spanning.is_empty() {
        segments.push(spanning);
    }
    flush_columns(&mut columns, &mut segments);
    segments
}

fn flush_columns(columns: &mut [Vec<Row>], segments: &mut Vec<Vec<Row>>) {
    for column in columns.iter_mut() {
        if !column.is_empty() {
            segments.push(std::mem::take(column));
        }
    }
}

fn crosses_any(bounds: &PixelRect, gutters: &[Gutter]) -> bool {
    gutters
        .iter()
        .any(|gutter| bounds.x < gutter.start && bounds.right() > gutter.end)
}

fn column_index(bounds: &PixelRect, gutters: &[Gutter]) -> usize {
    let center = bounds.center_x();
    gutters
        .iter()
        .take_while(|gutter| center > gutter.start)
        .count()
}

fn find_gutters(rows: &[Row], body_height: f32) -> Vec<Gutter> {
    let Some(extent) = union_all(rows.iter().map(|row| row.bounds)) else {
        return Vec::new();
    };
    let narrow: Vec<&PixelRect> = rows
        .iter()
        .map(|row| &row.bounds)
        .filter(|bounds| bounds.width < extent.width * SPANNING_LINE_MIN_SHARE)
        .collect();
    let narrow_share = narrow.len() as f32 / rows.len() as f32;
    if narrow_share <= COLUMN_LAYOUT_MIN_NARROW_SHARE || narrow.len() < MIN_COLUMN_LINES * 2 {
        return Vec::new();
    }
    let mut spans: Vec<(f32, f32, usize)> = Vec::new();
    let mut sorted = narrow;
    sorted.sort_by(|a, b| a.x.total_cmp(&b.x));
    for bounds in sorted {
        match spans.last_mut() {
            Some((_, end, count)) if bounds.x <= *end + body_height * MIN_GUTTER_RATIO => {
                *end = end.max(bounds.right());
                *count += 1;
            }
            _ => spans.push((bounds.x, bounds.right(), 1)),
        }
    }
    if spans.len() < 2 || spans.iter().any(|(_, _, count)| *count < MIN_COLUMN_LINES) {
        return Vec::new();
    }
    spans
        .windows(2)
        .map(|pair| Gutter {
            start: pair[0].1,
            end: pair[1].0,
        })
        .collect()
}

struct Paragraph {
    rows: Vec<Row>,
}

impl Paragraph {
    fn into_block(self, body_height: f32, scale: Scale) -> ExtractedBlock {
        let bounds = union_all(self.rows.iter().map(|row| row.bounds));
        let mean_height =
            self.rows.iter().map(|row| row.bounds.height).sum::<f32>() / self.rows.len() as f32;
        let kind = if self.rows.len() <= HEADING_MAX_LINES
            && mean_height > body_height * HEADING_HEIGHT_RATIO
        {
            BlockKind::Heading
        } else {
            BlockKind::Paragraph
        };
        ExtractedBlock {
            kind,
            text: join_lines(&self.rows),
            rect: bounds.map(|bounds| scale.to_points(bounds)),
            ocr_confidence: self.mean_confidence(),
        }
    }

    fn mean_confidence(&self) -> Option<f32> {
        let word_count: usize = self.rows.iter().map(|row| row.word_count).sum();
        if word_count == 0 {
            return None;
        }
        let confidence_sum: f32 = self.rows.iter().map(|row| row.confidence_sum).sum();
        Some(confidence_sum / word_count as f32)
    }
}

fn paragraphs(rows: Vec<Row>, body_height: f32) -> Vec<Paragraph> {
    let left = rows
        .iter()
        .map(|row| row.bounds.x)
        .fold(f32::INFINITY, f32::min);
    let indent = body_height * PARAGRAPH_INDENT_RATIO;
    let mut result: Vec<Paragraph> = Vec::new();
    for row in rows {
        let starts_new = match result.last().and_then(|paragraph| paragraph.rows.last()) {
            None => true,
            Some(previous) => {
                let gap = row.bounds.y - previous.bounds.bottom();
                let indented = row.bounds.x - left > indent && previous.bounds.x - left <= indent;
                gap > body_height * PARAGRAPH_GAP_RATIO
                    || is_large(&row, body_height) != is_large(previous, body_height)
                    || indented
            }
        };
        match result.last_mut() {
            Some(paragraph) if !starts_new => paragraph.rows.push(row),
            _ => result.push(Paragraph { rows: vec![row] }),
        }
    }
    result
}

fn is_large(row: &Row, body_height: f32) -> bool {
    row.bounds.height > body_height * HEADING_HEIGHT_RATIO
}

fn join_lines(rows: &[Row]) -> String {
    let mut text = String::new();
    for row in rows {
        let next = row.text.as_str();
        let joins_hyphen = text.ends_with(LINE_BREAK_HYPHEN)
            && next.chars().next().is_some_and(char::is_lowercase);
        if joins_hyphen {
            text.pop();
        } else if !text.is_empty() {
            text.push_str(WORD_SEPARATOR);
        }
        text.push_str(next);
    }
    text
}

fn join_words<'a>(words: impl Iterator<Item = &'a OcrWord>) -> String {
    words
        .map(|word| word.text.trim())
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join(WORD_SEPARATOR)
}

fn union_all(mut rects: impl Iterator<Item = PixelRect>) -> Option<PixelRect> {
    let first = rects.next()?;
    Some(rects.fold(first, |acc, rect| acc.union(&rect)))
}

fn median(mut values: Vec<f32>) -> Option<f32> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(f32::total_cmp);
    Some(values[values.len() / 2])
}

pub fn page_fraction(region: Rect, page: PageSize) -> Option<Rect> {
    if page.width_pt <= 0.0 || page.height_pt <= 0.0 {
        return None;
    }
    let left = region.x.max(0.0);
    let top = region.y.max(0.0);
    let right = (region.x + region.width).min(page.width_pt);
    let bottom = (region.y + region.height).min(page.height_pt);
    if right <= left || bottom <= top {
        return None;
    }
    Some(Rect {
        x: left / page.width_pt,
        y: top / page.height_pt,
        width: (right - left) / page.width_pt,
        height: (bottom - top) / page.height_pt,
    })
}

pub fn whole_page_figure(page: PageSize) -> ExtractedBlock {
    ExtractedBlock {
        kind: BlockKind::Figure,
        text: String::new(),
        rect: Some(Rect {
            x: 0.0,
            y: 0.0,
            width: page.width_pt,
            height: page.height_pt,
        }),
        ocr_confidence: None,
    }
}
