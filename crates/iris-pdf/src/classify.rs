use iris_domain::document::BlockKind;

use crate::blocks::TextBlock;
use crate::layout::Bounds;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageContext {
    pub body_size: f32,
    pub in_references: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClassifiedBlock {
    pub kind: BlockKind,
    pub text: String,
    pub bounds: Bounds,
    pub size: f32,
    pub first_line_indented: Option<bool>,
}

pub const HEADING_SIZE_RATIO: f32 = 1.1;
pub const HEADING_MAX_LINES: usize = 3;
pub const HEADING_BOLD_RATIO: f32 = 0.8;
pub const FORMULA_MATH_RATIO: f32 = 0.3;
pub const FOOTNOTE_SIZE_RATIO: f32 = 0.92;
pub const BODY_SIZE_FLOOR_RATIO: f32 = 0.95;
const CAPTION_PREFIXES: [&str; 8] = [
    "figure",
    "fig.",
    "table",
    "listing",
    "algorithm",
    "chart",
    "figura",
    "tabla",
];
const CAPTION_LABEL_ENDINGS: [char; 2] = [':', '.'];
const CAPTION_SEPARATORS: [&str; 5] = [":", ".", "-", "\u{2013}", "\u{2014}"];
const REFERENCE_HEADINGS: [&str; 7] = [
    "references",
    "bibliography",
    "works cited",
    "literature cited",
    "referencias",
    "bibliograf\u{ed}a",
    "literatur",
];

pub fn is_caption(text: &str) -> bool {
    let mut tokens = text.split_whitespace();
    let (Some(prefix), Some(label)) = (tokens.next(), tokens.next()) else {
        return false;
    };
    if !CAPTION_PREFIXES.contains(&prefix.to_lowercase().as_str()) {
        return false;
    }
    let starts_like_label = label
        .chars()
        .next()
        .is_some_and(|ch| ch.is_ascii_digit() || ch.is_uppercase());
    let label_closed = label.ends_with(CAPTION_LABEL_ENDINGS);
    let separated = tokens
        .next()
        .is_some_and(|token| CAPTION_SEPARATORS.contains(&token));
    starts_like_label && (label_closed || separated)
}

fn is_reference_heading(text: &str) -> bool {
    let normalized: String = text
        .trim_start_matches(|ch: char| !ch.is_alphabetic())
        .trim_end_matches(|ch: char| !ch.is_alphabetic())
        .to_lowercase();
    REFERENCE_HEADINGS.contains(&normalized.as_str())
}

fn is_heading(block: &TextBlock, body_size: f32) -> bool {
    let short = block.lines.len() <= HEADING_MAX_LINES;
    let larger = block.size() >= body_size * HEADING_SIZE_RATIO;
    let bold = block.ratio(|glyph| glyph.font.bold) >= HEADING_BOLD_RATIO;
    short && (larger || bold)
}

fn has_letters(block: &TextBlock) -> bool {
    block
        .lines
        .iter()
        .any(|line| line.glyphs.iter().any(|glyph| glyph.ch.is_alphabetic()))
}

fn is_footnote(index: usize, blocks: &[TextBlock], body_size: f32) -> bool {
    let block = &blocks[index];
    if block.size() > body_size * FOOTNOTE_SIZE_RATIO {
        return false;
    }
    let body_floor = body_size * BODY_SIZE_FLOOR_RATIO;
    !blocks.iter().enumerate().any(|(other_index, other)| {
        other_index != index
            && other.bounds.top > block.bounds.top
            && other.size() >= body_floor
            && has_letters(other)
    })
}

fn strip_bullet(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) if crate::blocks::BULLETS.contains(&first) => {
            chars.as_str().trim_start().to_string()
        }
        _ => text.to_string(),
    }
}

fn kind_of(
    index: usize,
    blocks: &[TextBlock],
    text: &str,
    context: PageContext,
    in_references: bool,
) -> BlockKind {
    let block = &blocks[index];
    if block.is_monospace() {
        return BlockKind::Code;
    }
    if block.ratio(|glyph| glyph.font.math) >= FORMULA_MATH_RATIO {
        return BlockKind::Formula;
    }
    if is_caption(text) {
        return BlockKind::Caption;
    }
    if is_heading(block, context.body_size) {
        return BlockKind::Heading;
    }
    if in_references {
        return BlockKind::Reference;
    }
    let first_line = block.lines.first().map(crate::lines::Line::text);
    if first_line.is_some_and(|line| crate::blocks::list_marker_chars(&line).is_some()) {
        return BlockKind::ListItem;
    }
    if is_footnote(index, blocks, context.body_size) {
        return BlockKind::Footnote;
    }
    BlockKind::Paragraph
}

pub fn classify_blocks(blocks: Vec<TextBlock>, context: PageContext) -> Vec<ClassifiedBlock> {
    let blocks = crate::blocks::split_run_in_labels(blocks);
    let mut in_references = context.in_references;
    let mut classified = Vec::with_capacity(blocks.len());
    for index in 0..blocks.len() {
        let block = &blocks[index];
        if let Some(region) = &block.region {
            classified.push(ClassifiedBlock {
                kind: region.kind,
                text: region.text.clone(),
                bounds: block.bounds,
                size: 0.0,
                first_line_indented: None,
            });
            continue;
        }
        let raw = block.raw_text();
        let kind = kind_of(index, &blocks, &raw, context, in_references);
        if kind == BlockKind::Heading {
            in_references = is_reference_heading(&raw);
        }
        let text = if kind == BlockKind::ListItem {
            strip_bullet(&raw)
        } else {
            raw
        };
        classified.push(ClassifiedBlock {
            kind,
            text,
            bounds: block.bounds,
            size: block.size(),
            first_line_indented: block.first_line_indented(),
        });
    }
    classified
}

pub fn references_state_after(blocks: &[ClassifiedBlock]) -> Option<bool> {
    blocks
        .iter()
        .rev()
        .find(|block| block.kind == BlockKind::Heading)
        .map(|heading| is_reference_heading(&heading.text))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::blocks::group_blocks;
    use crate::layout::{FontTraits, Glyph};
    use crate::lines::group_lines;
    use crate::lines::tests::{BODY, word_glyphs};

    const LEFT: f32 = 50.0;

    fn styled(text: &str, baseline: f32, size: f32, font: FontTraits) -> Vec<Glyph> {
        word_glyphs(text, LEFT, baseline, size)
            .into_iter()
            .map(|glyph| Glyph { font, ..glyph })
            .collect()
    }

    fn plain(text: &str, baseline: f32, size: f32) -> Vec<Glyph> {
        styled(text, baseline, size, FontTraits::default())
    }

    fn classify(glyphs: Vec<Glyph>, in_references: bool) -> Vec<(BlockKind, String)> {
        let context = PageContext {
            body_size: BODY,
            in_references,
        };
        classify_blocks(group_blocks(group_lines(&glyphs)), context)
            .into_iter()
            .map(|block| (block.kind, block.text))
            .collect()
    }

    fn kinds(glyphs: Vec<Glyph>) -> Vec<BlockKind> {
        classify(glyphs, false)
            .into_iter()
            .map(|(kind, _)| kind)
            .collect()
    }

    const BOLD: FontTraits = FontTraits {
        monospace: false,
        bold: true,
        italic: false,
        math: false,
    };
    const MONO: FontTraits = FontTraits {
        monospace: true,
        bold: false,
        italic: false,
        math: false,
    };
    const MATH: FontTraits = FontTraits {
        monospace: false,
        bold: false,
        italic: true,
        math: true,
    };

    #[test]
    fn larger_font_is_heading_and_body_is_paragraph() {
        let mut glyphs = plain("Chapter One", 100.0, 17.0);
        glyphs.extend(plain("Every evening she climbed", 140.0, BODY));
        assert_eq!(
            kinds(glyphs),
            vec![BlockKind::Heading, BlockKind::Paragraph]
        );
    }

    #[test]
    fn short_bold_block_at_body_size_is_heading() {
        let mut glyphs = styled("3.1 A Store", 100.0, BODY, BOLD);
        glyphs.extend(plain("Our first store", 130.0, BODY));
        assert_eq!(
            kinds(glyphs),
            vec![BlockKind::Heading, BlockKind::Paragraph]
        );
    }

    #[test]
    fn monospace_block_is_code() {
        assert_eq!(
            kinds(styled("import sys", 100.0, BODY, MONO)),
            vec![BlockKind::Code]
        );
    }

    #[test]
    fn math_font_block_is_formula() {
        assert_eq!(
            kinds(styled("I = R(t)", 100.0, BODY, MATH)),
            vec![BlockKind::Formula]
        );
    }

    #[test]
    fn figure_and_table_labels_are_captions_but_prose_mentions_are_not() {
        let mut glyphs = plain("Figure 3-1. An append-only log", 100.0, BODY);
        glyphs.extend(plain("Table 1: Terminology", 140.0, BODY));
        glyphs.extend(plain("Table 1 summarises the results.", 180.0, BODY));
        assert_eq!(
            kinds(glyphs),
            vec![BlockKind::Caption, BlockKind::Caption, BlockKind::Paragraph]
        );
    }

    #[test]
    fn bullet_block_is_list_item_without_its_bullet() {
        let classified = classify(plain("• A hash index keeps", 100.0, BODY), false);
        assert_eq!(
            classified,
            vec![(BlockKind::ListItem, "A hash index keeps".to_string())]
        );
    }

    #[test]
    fn small_text_below_all_body_text_is_footnote() {
        let mut glyphs = plain("body text of the page", 100.0, BODY);
        glyphs.extend(plain("Here log means a sequence", 500.0, 8.0));
        assert_eq!(
            kinds(glyphs),
            vec![BlockKind::Paragraph, BlockKind::Footnote]
        );
    }

    #[test]
    fn small_text_above_body_text_is_not_footnote() {
        let mut glyphs = plain("Abstract text in small type", 100.0, 8.5);
        glyphs.extend(plain("body text of the page", 200.0, BODY));
        assert_eq!(
            kinds(glyphs),
            vec![BlockKind::Paragraph, BlockKind::Paragraph]
        );
    }

    #[test]
    fn entries_after_references_heading_are_references_until_next_heading() {
        let mut glyphs = styled("References", 100.0, 12.0, BOLD);
        glyphs.extend(plain("[1] E. Voita. When a good", 130.0, BODY));
        glyphs.extend(styled("Appendix", 200.0, 12.0, BOLD));
        glyphs.extend(plain("More prose here", 230.0, BODY));
        assert_eq!(
            kinds(glyphs),
            vec![
                BlockKind::Heading,
                BlockKind::Reference,
                BlockKind::Heading,
                BlockKind::Paragraph
            ]
        );
    }

    #[test]
    fn bold_run_in_label_becomes_its_own_heading() {
        let mut glyphs = styled("Abstract.", 100.0, BODY, BOLD);
        glyphs.extend(word_glyphs(
            "Small models translate",
            LEFT + 48.0,
            100.0,
            BODY,
        ));
        glyphs.extend(plain("long documents locally.", 112.0, BODY));
        assert_eq!(
            classify(glyphs, false),
            vec![
                (BlockKind::Heading, "Abstract.".to_string()),
                (
                    BlockKind::Paragraph,
                    "Small models translate\nlong documents locally.".to_string()
                )
            ]
        );
    }

    #[test]
    fn references_state_carries_into_the_next_page() {
        let classified = classify(plain("[2] G. Dinu. Training", 100.0, BODY), true);
        assert_eq!(classified[0].0, BlockKind::Reference);
    }

    #[test]
    fn references_state_follows_the_last_heading() {
        let context = PageContext {
            body_size: BODY,
            in_references: false,
        };
        let mut glyphs = styled("6 Conclusion", 100.0, 12.0, BOLD);
        glyphs.extend(plain("For local translation", 130.0, BODY));
        glyphs.extend(styled("References", 200.0, 12.0, BOLD));
        let blocks = classify_blocks(group_blocks(group_lines(&glyphs)), context);
        assert_eq!(references_state_after(&blocks), Some(true));
        assert_eq!(references_state_after(&blocks[..2]), Some(false));
        assert_eq!(references_state_after(&blocks[1..2]), None);
    }
}
