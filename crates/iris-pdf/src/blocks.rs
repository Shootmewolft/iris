use iris_domain::document::BlockKind;

use crate::layout::Bounds;
use crate::lines::Line;

use crate::lines::{count_as_f32, dominant};

pub const MAX_LEADING_RATIO: f32 = 1.6;
pub const MAX_CODE_LEADING_RATIO: f32 = 3.8;
pub const INDENT_RATIO: f32 = 0.6;
pub const SIZE_TOLERANCE_RATIO: f32 = 0.12;
pub const MONOSPACE_LINE_RATIO: f32 = 0.8;
pub const CODE_REACH_RATIO: f32 = 4.0;
pub const RUN_IN_MAX_WORDS: usize = 4;
const RUN_IN_ENDINGS: [char; 2] = ['.', ':'];
pub const BOLD_LINE_RATIO: f32 = 0.8;
pub const MATH_LINE_RATIO: f32 = 0.3;
pub const BULLETS: [char; 9] = ['•', '◦', '▪', '‣', '∙', '●', '○', '■', '□'];
const MAX_ENUMERATOR_DIGITS: usize = 3;
const ENUMERATOR_CLOSERS: [char; 2] = ['.', ')'];
const ENUMERATOR_OPENER: char = '(';
const LINE_BREAK: &str = "\n";

#[derive(Debug, Clone, Copy, PartialEq)]
struct LineStyle {
    size: f32,
    monospace: bool,
    bold: bool,
    math: bool,
}

impl LineStyle {
    fn of(line: &Line) -> Self {
        LineStyle {
            size: line.size,
            monospace: line.ratio(|glyph| glyph.font.monospace) >= MONOSPACE_LINE_RATIO,
            bold: line.ratio(|glyph| glyph.font.bold) >= BOLD_LINE_RATIO,
            math: line.ratio(|glyph| glyph.font.math) >= MATH_LINE_RATIO,
        }
    }

    fn compatible(&self, other: &LineStyle) -> bool {
        (self.size - other.size).abs() <= SIZE_TOLERANCE_RATIO * self.size.max(other.size)
            && self.monospace == other.monospace
            && self.bold == other.bold
            && self.math == other.math
    }
}

pub fn list_marker_chars(text: &str) -> Option<usize> {
    let (marker, rest) = text.split_once(char::is_whitespace)?;
    if rest.trim().is_empty() {
        return None;
    }
    let mut chars = marker.chars();
    let first = chars.next()?;
    if BULLETS.contains(&first) {
        return (marker.chars().count() == 1).then_some(1);
    }
    let body = marker.strip_prefix(ENUMERATOR_OPENER).unwrap_or(marker);
    let closer = body.chars().last()?;
    if !ENUMERATOR_CLOSERS.contains(&closer) {
        return None;
    }
    let label = &body[..body.len() - closer.len_utf8()];
    let numeric = !label.is_empty()
        && label.len() <= MAX_ENUMERATOR_DIGITS
        && label.chars().all(|ch| ch.is_ascii_digit());
    let lettered = label.chars().count() == 1
        && label.chars().all(|ch| ch.is_ascii_lowercase())
        && (closer != '.' || marker.starts_with(ENUMERATOR_OPENER));
    (numeric || lettered).then(|| marker.chars().count())
}

fn hanging_x(line: &Line) -> Option<f32> {
    let marker = list_marker_chars(&line.text())?;
    line.glyphs.get(marker).map(|glyph| glyph.bounds.x0)
}

pub fn starts_with_bullet(line: &Line) -> bool {
    line.first_char().is_some_and(|ch| BULLETS.contains(&ch))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Region {
    pub kind: BlockKind,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextBlock {
    pub lines: Vec<Line>,
    pub bounds: Bounds,
    pub region: Option<Region>,
}

impl TextBlock {
    fn from_lines(lines: Vec<Line>) -> Option<Self> {
        let bounds = crate::layout::union_bounds(lines.iter().map(|line| &line.bounds))?;
        Some(TextBlock {
            lines,
            bounds,
            region: None,
        })
    }

    fn start(line: Line) -> Self {
        TextBlock {
            bounds: line.bounds,
            lines: vec![line],
            region: None,
        }
    }

    pub fn region(bounds: Bounds, kind: BlockKind, text: String) -> Self {
        TextBlock {
            lines: Vec::new(),
            bounds,
            region: Some(Region { kind, text }),
        }
    }

    fn push(&mut self, line: Line) {
        self.bounds = self.bounds.union(&line.bounds);
        self.lines.push(line);
    }

    pub fn left(&self) -> f32 {
        self.lines
            .iter()
            .map(|line| line.bounds.x0)
            .fold(f32::INFINITY, f32::min)
    }

    pub fn size(&self) -> f32 {
        dominant(
            self.lines
                .iter()
                .flat_map(|line| line.glyphs.iter().map(|glyph| glyph.size)),
        )
        .unwrap_or_default()
    }

    pub fn ratio(&self, predicate: impl Fn(&crate::layout::Glyph) -> bool) -> f32 {
        let total: usize = self.lines.iter().map(|line| line.glyphs.len()).sum();
        if total == 0 {
            return 0.0;
        }
        let matching = self
            .lines
            .iter()
            .flat_map(|line| line.glyphs.iter())
            .filter(|glyph| predicate(glyph))
            .count();
        count_as_f32(matching) / count_as_f32(total)
    }

    pub fn is_monospace(&self) -> bool {
        self.ratio(|glyph| glyph.font.monospace) >= MONOSPACE_LINE_RATIO
    }

    pub fn first_line_indented(&self) -> Option<bool> {
        let (first, rest) = self.lines.split_first()?;
        let rest_left = rest.iter().map(|line| line.bounds.x0).reduce(f32::min)?;
        Some(first.bounds.x0 - rest_left > INDENT_RATIO * first.size)
    }

    pub fn raw_text(&self) -> String {
        if self.is_monospace() {
            self.monospace_text()
        } else {
            self.lines
                .iter()
                .map(Line::text)
                .collect::<Vec<_>>()
                .join(LINE_BREAK)
        }
    }

    fn monospace_text(&self) -> String {
        let origin = self.left();
        let cell = dominant(
            self.lines
                .iter()
                .flat_map(|line| line.glyphs.iter())
                .filter(|glyph| glyph.font.monospace)
                .map(|glyph| glyph.bounds.width()),
        )
        .unwrap_or_default();
        let leading = dominant(
            self.lines
                .windows(2)
                .map(|pair| pair[1].baseline - pair[0].baseline),
        );
        let mut rows: Vec<String> = Vec::new();
        let mut previous: Option<&Line> = None;
        for line in &self.lines {
            if let (Some(before), Some(step)) = (previous, leading)
                && step > 0.0
            {
                let skipped = ((line.baseline - before.baseline) / step).round() as usize;
                rows.extend(std::iter::repeat_n(
                    String::new(),
                    skipped.saturating_sub(1),
                ));
            }
            rows.push(line.monospace_text(origin, cell));
            previous = Some(line);
        }
        rows.join(LINE_BREAK)
    }

    fn accepts(&self, line: &Line) -> bool {
        let Some(last) = self.lines.last() else {
            return false;
        };
        let style = LineStyle::of(line);
        let last_style = LineStyle::of(last);
        if !style.compatible(&last_style) || starts_with_bullet(line) {
            return false;
        }
        let delta = line.baseline - last.baseline;
        let leading_ratio = if style.monospace {
            MAX_CODE_LEADING_RATIO
        } else {
            MAX_LEADING_RATIO
        };
        if delta <= 0.0 || delta > leading_ratio * style.size.max(last_style.size) {
            return false;
        }
        let reach = if style.monospace {
            CODE_REACH_RATIO * style.size
        } else {
            0.0
        };
        let reachable = Bounds {
            x0: self.bounds.x0 - reach,
            x1: self.bounds.x1 + reach,
            ..self.bounds
        };
        if line.bounds.horizontal_overlap(&reachable) <= 0.0 {
            return false;
        }
        if style.monospace || style.bold {
            return true;
        }
        let indent = INDENT_RATIO * style.size;
        if line.bounds.x0 - self.left() <= indent {
            return true;
        }
        self.lines
            .first()
            .and_then(hanging_x)
            .is_some_and(|hanging| (line.bounds.x0 - hanging).abs() <= indent)
    }
}

fn run_in_split(block: &TextBlock) -> Option<(TextBlock, TextBlock)> {
    let (first, rest) = block.lines.split_first()?;
    let label_len = first
        .glyphs
        .iter()
        .take_while(|glyph| glyph.font.bold)
        .count();
    if label_len == 0 || label_len == first.glyphs.len() {
        return None;
    }
    let label = Line::from_glyphs(first.glyphs[..label_len].to_vec())?;
    let remainder = Line::from_glyphs(first.glyphs[label_len..].to_vec())?;
    let label_text = label.text();
    let short = label_text.split_whitespace().count() <= RUN_IN_MAX_WORDS;
    let closed = label_text.ends_with(RUN_IN_ENDINGS);
    let body_regular = remainder.ratio(|glyph| glyph.font.bold) < BOLD_LINE_RATIO;
    if !(short && closed && body_regular) {
        return None;
    }
    let mut body_lines = vec![remainder];
    body_lines.extend(rest.iter().cloned());
    Some((TextBlock::start(label), TextBlock::from_lines(body_lines)?))
}

pub fn split_run_in_labels(blocks: Vec<TextBlock>) -> Vec<TextBlock> {
    let mut split = Vec::with_capacity(blocks.len());
    for block in blocks {
        match run_in_split(&block) {
            Some((label, body)) => {
                split.push(label);
                split.push(body);
            }
            None => split.push(block),
        }
    }
    split
}

pub fn group_blocks(lines: Vec<Line>) -> Vec<TextBlock> {
    let mut blocks: Vec<TextBlock> = Vec::new();
    for line in lines {
        let target = blocks
            .iter()
            .enumerate()
            .filter(|(_, block)| block.accepts(&line))
            .min_by(|(_, a), (_, b)| {
                let a_gap = line.baseline - a.lines.last().map_or(0.0, |last| last.baseline);
                let b_gap = line.baseline - b.lines.last().map_or(0.0, |last| last.baseline);
                a_gap.total_cmp(&b_gap)
            })
            .map(|(index, _)| index);
        match target {
            Some(index) => blocks[index].push(line),
            None => blocks.push(TextBlock::start(line)),
        }
    }
    blocks
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::layout::Glyph;
    use crate::lines::group_lines;
    use crate::lines::tests::{BODY, word_glyphs};

    const LEADING: f32 = 12.0;
    const LEFT: f32 = 50.0;
    const INDENT: f32 = 15.0;

    fn rows(rows: &[(&str, f32, f32, f32)]) -> Vec<Glyph> {
        rows.iter()
            .flat_map(|(text, x, baseline, size)| word_glyphs(text, *x, *baseline, *size))
            .collect()
    }

    fn block_texts(glyphs: &[Glyph]) -> Vec<String> {
        group_blocks(group_lines(glyphs))
            .iter()
            .map(TextBlock::raw_text)
            .collect()
    }

    fn monospace(mut glyphs: Vec<Glyph>) -> Vec<Glyph> {
        for glyph in &mut glyphs {
            glyph.font.monospace = true;
        }
        glyphs
    }

    #[test]
    fn indented_line_starts_a_new_paragraph_without_vertical_gap() {
        let glyphs = rows(&[
            ("first paragraph starts", LEFT + INDENT, 100.0, BODY),
            ("and ends here.", LEFT, 100.0 + LEADING, BODY),
            (
                "second paragraph",
                LEFT + INDENT,
                100.0 + 2.0 * LEADING,
                BODY,
            ),
            ("goes on.", LEFT, 100.0 + 3.0 * LEADING, BODY),
        ]);
        assert_eq!(
            block_texts(&glyphs),
            vec![
                "first paragraph starts\nand ends here.",
                "second paragraph\ngoes on."
            ]
        );
    }

    #[test]
    fn large_vertical_gap_splits_blocks() {
        let glyphs = rows(&[
            ("one", LEFT, 100.0, BODY),
            ("two", LEFT, 100.0 + 3.0 * LEADING, BODY),
        ]);
        assert_eq!(block_texts(&glyphs), vec!["one", "two"]);
    }

    #[test]
    fn font_size_change_splits_heading_from_body() {
        let glyphs = rows(&[
            ("Heading", LEFT, 100.0, 14.0),
            ("body text", LEFT, 100.0 + 16.0, BODY),
        ]);
        assert_eq!(block_texts(&glyphs), vec!["Heading", "body text"]);
    }

    #[test]
    fn bullets_start_items_and_hanging_lines_stay_with_their_item() {
        let glyphs = rows(&[
            ("• first item", LEFT, 100.0, BODY),
            ("continues", LEFT + 8.0, 100.0 + LEADING, BODY),
            ("• second item", LEFT, 100.0 + 2.0 * LEADING, BODY),
        ]);
        assert_eq!(
            block_texts(&glyphs),
            vec!["• first item\ncontinues", "• second item"]
        );
    }

    #[test]
    fn two_columns_on_shared_baselines_form_two_blocks() {
        let glyphs = rows(&[
            ("left one", LEFT, 100.0, BODY),
            ("right one", 300.0, 100.0, BODY),
            ("left two", LEFT, 100.0 + LEADING, BODY),
            ("right two", 300.0, 100.0 + LEADING, BODY),
        ]);
        assert_eq!(
            block_texts(&glyphs),
            vec!["left one\nleft two", "right one\nright two"]
        );
    }

    #[test]
    fn code_block_keeps_blank_lines_and_indentation() {
        let cell = BODY * 0.5;
        let glyphs = monospace(rows(&[
            ("import sys", LEFT, 100.0, BODY),
            ("def put():", LEFT, 100.0 + 2.0 * LEADING, BODY),
            ("pass", LEFT + 4.0 * cell, 100.0 + 3.0 * LEADING, BODY),
        ]));
        assert_eq!(
            block_texts(&glyphs),
            vec!["import sys\n\ndef put():\n    pass"]
        );
    }

    #[test]
    fn prose_line_with_inline_code_stays_in_its_paragraph() {
        let mut glyphs = rows(&[("Calling", LEFT + INDENT, 100.0, BODY)]);
        glyphs.extend(monospace(rows(&[(
            "put(city,lima)",
            LEFT + INDENT + 38.0,
            100.0,
            BODY,
        )])));
        glyphs.extend(rows(&[("the file keeps it.", LEFT, 100.0 + LEADING, BODY)]));
        assert_eq!(
            block_texts(&glyphs),
            vec!["Calling put(city,lima)\nthe file keeps it."]
        );
    }

    #[test]
    fn dedented_closing_line_stays_in_the_code_block() {
        let cell = BODY * 0.5;
        let glyphs = monospace(rows(&[
            ("let x = 1;", LEFT + 4.0 * cell, 100.0, BODY),
            ("}", LEFT, 100.0 + LEADING, BODY),
        ]));
        assert_eq!(block_texts(&glyphs), vec!["    let x = 1;\n}"]);
    }

    #[test]
    fn code_and_prose_never_share_a_block() {
        let mut glyphs = monospace(rows(&[("x = 1", LEFT, 100.0, BODY)]));
        glyphs.extend(rows(&[("Calling it", LEFT, 100.0 + LEADING, BODY)]));
        assert_eq!(block_texts(&glyphs), vec!["x = 1", "Calling it"]);
    }
}
