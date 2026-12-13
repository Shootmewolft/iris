use iris_domain::document::BlockKind;

use crate::classify::ClassifiedBlock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinKind {
    Prose,
    Code,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Continuation {
    pub target: usize,
    pub source: usize,
    pub kind: JoinKind,
}

const TERMINAL_PUNCTUATION: [char; 5] = ['.', '!', '?', '\u{2026}', ':'];
const CLOSING_MARKS: [char; 7] = ['"', '\'', '\u{201d}', '\u{2019}', ')', ']', '\u{bb}'];
const FIGURE_CAPTION_PREFIXES: [&str; 3] = ["figure", "fig.", "figura"];
const FIGURE_LABEL_MAX_CHARS: usize = 40;
const COLUMN_RISE_RATIO: f32 = 1.0;
const SIZE_TOLERANCE_RATIO: f32 = 0.12;
const LINE_BREAK: char = '\n';

fn is_finished(text: &str) -> bool {
    text.trim_end()
        .trim_end_matches(CLOSING_MARKS)
        .ends_with(TERMINAL_PUNCTUATION)
}

fn starts_lowercase(text: &str) -> bool {
    text.trim_start()
        .chars()
        .next()
        .is_some_and(char::is_lowercase)
}

fn reads_as_continuation(block: &ClassifiedBlock) -> bool {
    match block.kind {
        BlockKind::Code => true,
        BlockKind::Paragraph => {
            starts_lowercase(&block.text) || block.first_line_indented == Some(false)
        }
        _ => false,
    }
}

fn same_size(previous: &ClassifiedBlock, next: &ClassifiedBlock) -> bool {
    (previous.size - next.size).abs() <= SIZE_TOLERANCE_RATIO * previous.size.max(next.size)
}

fn indented_layout(blocks: &[ClassifiedBlock]) -> bool {
    let paragraphs = blocks
        .iter()
        .filter(|block| block.kind == BlockKind::Paragraph);
    let indented = paragraphs
        .clone()
        .filter(|block| block.first_line_indented == Some(true))
        .count();
    let flush = paragraphs
        .filter(|block| block.first_line_indented == Some(false))
        .count();
    indented > flush
}

fn continues_prose(previous: &ClassifiedBlock, next: &ClassifiedBlock, indented: bool) -> bool {
    let flush = next.first_line_indented == Some(false);
    if is_finished(&previous.text) {
        indented && flush
    } else {
        starts_lowercase(&next.text) || flush
    }
}

fn join_kind(
    previous: &ClassifiedBlock,
    next: &ClassifiedBlock,
    indented: bool,
) -> Option<JoinKind> {
    if !same_size(previous, next) {
        return None;
    }
    match (previous.kind, next.kind) {
        (BlockKind::Code, BlockKind::Code) => Some(JoinKind::Code),
        (BlockKind::Paragraph | BlockKind::ListItem, BlockKind::Paragraph)
            if continues_prose(previous, next, indented) =>
        {
            Some(JoinKind::Prose)
        }
        _ => None,
    }
}

fn is_figure_caption(block: &ClassifiedBlock) -> bool {
    block.kind == BlockKind::Caption
        && block
            .text
            .split_whitespace()
            .next()
            .is_some_and(|word| FIGURE_CAPTION_PREFIXES.contains(&word.to_lowercase().as_str()))
}

fn is_figure_label(block: &ClassifiedBlock) -> bool {
    block.kind != BlockKind::Paragraph || block.text.chars().count() <= FIGURE_LABEL_MAX_CHARS
}

fn source_index(page: &[ClassifiedBlock]) -> Option<usize> {
    let leading_figure = page
        .iter()
        .position(is_figure_caption)
        .filter(|&caption| page[..caption].iter().all(is_figure_label));
    let source = leading_figure.map_or(0, |caption| caption + 1);
    (source < page.len()).then_some(source)
}

fn target_index(page: &[ClassifiedBlock]) -> Option<usize> {
    page.iter()
        .rposition(|block| block.kind != BlockKind::Footnote)
}

pub fn find_continuation(
    page: &[ClassifiedBlock],
    next_page: &[ClassifiedBlock],
) -> Option<Continuation> {
    let target = target_index(page)?;
    if source_index(page) == Some(target) && reads_as_continuation(&page[target]) {
        return None;
    }
    let source = source_index(next_page)?;
    let kind = join_kind(&page[target], &next_page[source], indented_layout(page))?;
    Some(Continuation {
        target,
        source,
        kind,
    })
}

pub fn append(target: &mut ClassifiedBlock, source: &ClassifiedBlock) {
    target.text.push(LINE_BREAK);
    target.text.push_str(&source.text);
}

fn starts_new_column(previous: &ClassifiedBlock, next: &ClassifiedBlock) -> bool {
    next.bounds.top < previous.bounds.top - COLUMN_RISE_RATIO * previous.size
        && next.bounds.x0 > previous.bounds.x0
}

pub fn join_columns(blocks: Vec<ClassifiedBlock>) -> Vec<ClassifiedBlock> {
    let indented = indented_layout(&blocks);
    let mut joined: Vec<ClassifiedBlock> = Vec::with_capacity(blocks.len());
    for block in blocks {
        if let Some(previous) = joined.last_mut()
            && starts_new_column(previous, &block)
            && join_kind(previous, &block, indented).is_some()
        {
            append(previous, &block);
            continue;
        }
        joined.push(block);
    }
    joined
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Bounds;

    const BODY: f32 = 10.0;

    fn block(kind: BlockKind, text: &str, indented: Option<bool>) -> ClassifiedBlock {
        placed(kind, text, indented, 50.0, 100.0)
    }

    fn placed(
        kind: BlockKind,
        text: &str,
        indented: Option<bool>,
        x0: f32,
        top: f32,
    ) -> ClassifiedBlock {
        ClassifiedBlock {
            kind,
            text: text.to_string(),
            bounds: Bounds {
                x0,
                x1: x0 + 200.0,
                top,
                bottom: top + 50.0,
            },
            size: BODY,
            first_line_indented: indented,
        }
    }

    fn paragraph(text: &str) -> ClassifiedBlock {
        block(BlockKind::Paragraph, text, Some(true))
    }

    #[test]
    fn unfinished_paragraph_joins_lowercase_start_of_next_page() {
        let page = vec![
            paragraph("Intro."),
            paragraph("grown shorter and less careful with"),
        ];
        let next = vec![paragraph("every passing season."), paragraph("She found")];
        assert_eq!(
            find_continuation(&page, &next),
            Some(Continuation {
                target: 1,
                source: 0,
                kind: JoinKind::Prose
            })
        );
    }

    #[test]
    fn finished_paragraph_does_not_join() {
        let page = vec![paragraph("It was over.")];
        let next = vec![paragraph("and then")];
        assert_eq!(find_continuation(&page, &next), None);
    }

    #[test]
    fn indented_capitalised_paragraph_does_not_join() {
        let page = vec![paragraph("Intro."), paragraph("the list of the")];
        let next = vec![block(BlockKind::Paragraph, "Second thoughts", Some(true))];
        assert_eq!(find_continuation(&page, &next), None);
    }

    #[test]
    fn flush_left_continuation_joins_even_when_not_lowercase() {
        let page = vec![
            paragraph("Intro."),
            paragraph("translation without context"),
        ];
        let next = vec![block(
            BlockKind::Paragraph,
            "(S), paragraph-level",
            Some(false),
        )];
        assert_eq!(
            find_continuation(&page, &next).map(|found| found.kind),
            Some(JoinKind::Prose)
        );
    }

    #[test]
    fn flush_left_start_after_a_full_stop_joins_in_indented_layouts() {
        let page = vec![
            paragraph("First."),
            paragraph("Second. We recommend a human evaluation."),
        ];
        let next = vec![block(
            BlockKind::Paragraph,
            "In addition, the books",
            Some(false),
        )];
        assert_eq!(
            find_continuation(&page, &next).map(|found| found.kind),
            Some(JoinKind::Prose)
        );
    }

    #[test]
    fn flush_left_start_after_a_full_stop_does_not_join_in_block_layouts() {
        let page = vec![
            block(BlockKind::Paragraph, "First.", Some(false)),
            block(BlockKind::Paragraph, "Second ends.", Some(false)),
        ];
        let next = vec![block(BlockKind::Paragraph, "Third starts", Some(false))];
        assert_eq!(find_continuation(&page, &next), None);
    }

    #[test]
    fn code_split_across_pages_joins() {
        let page = vec![
            paragraph("Intro."),
            block(BlockKind::Code, "fn main() {", None),
        ];
        let next = vec![block(BlockKind::Code, "}", None)];
        assert_eq!(
            find_continuation(&page, &next),
            Some(Continuation {
                target: 1,
                source: 0,
                kind: JoinKind::Code
            })
        );
    }

    #[test]
    fn trailing_footnotes_are_skipped_to_find_the_target() {
        let page = vec![
            paragraph("Intro."),
            paragraph("kept up to"),
            block(BlockKind::Footnote, "Here log means", None),
        ];
        let next = vec![paragraph("date.")];
        assert_eq!(
            find_continuation(&page, &next).map(|found| found.target),
            Some(1)
        );
    }

    #[test]
    fn leading_figure_labels_and_caption_are_skipped_to_find_the_source() {
        let page = vec![paragraph("Intro."), paragraph("kept up to")];
        let next = vec![
            block(BlockKind::Code, "segment file", None),
            block(BlockKind::Paragraph, "append", None),
            block(BlockKind::Caption, "Figure 3-1. A log.", None),
            paragraph("date."),
        ];
        assert_eq!(
            find_continuation(&page, &next).map(|found| found.source),
            Some(3)
        );
    }

    #[test]
    fn a_page_whose_only_block_continues_the_previous_page_does_not_chain() {
        let page = vec![block(BlockKind::Paragraph, "middle of a long", Some(false))];
        let next = vec![paragraph("tail of the paragraph.")];
        assert_eq!(find_continuation(&page, &next), None);
    }

    #[test]
    fn append_joins_text_with_a_line_break() {
        let mut target = paragraph("extraction problems up-");
        append(&mut target, &paragraph("stream of translation"));
        assert_eq!(
            target.text,
            "extraction problems up-\nstream of translation"
        );
    }

    #[test]
    fn column_break_inside_a_page_is_joined() {
        let blocks = vec![
            placed(
                BlockKind::Paragraph,
                "The remain-\ning 23% were caused by extraction problems up-",
                Some(true),
                50.0,
                400.0,
            ),
            placed(
                BlockKind::Paragraph,
                "stream of translation: words.",
                Some(false),
                310.0,
                60.0,
            ),
            placed(
                BlockKind::Paragraph,
                "Context helped most.",
                Some(true),
                310.0,
                120.0,
            ),
        ];
        let joined = join_columns(blocks);
        let texts: Vec<&str> = joined.iter().map(|block| block.text.as_str()).collect();
        assert_eq!(
            texts,
            vec![
                "The remain-\ning 23% were caused by extraction problems up-\nstream of translation: words.",
                "Context helped most."
            ]
        );
    }

    #[test]
    fn column_join_keeps_the_rect_where_the_paragraph_starts() {
        let first = placed(
            BlockKind::Paragraph,
            "caused by extraction problems up-",
            Some(true),
            50.0,
            400.0,
        );
        let start = first.bounds;
        let blocks = vec![
            first,
            placed(
                BlockKind::Paragraph,
                "stream of translation.",
                Some(false),
                310.0,
                60.0,
            ),
        ];
        assert_eq!(join_columns(blocks)[0].bounds, start);
    }

    #[test]
    fn blocks_of_different_font_sizes_are_never_joined() {
        let mut cell = placed(BlockKind::Paragraph, "61 88 214", Some(false), 250.0, 360.0);
        cell.size = 7.0;
        let blocks = vec![
            cell,
            placed(
                BlockKind::Paragraph,
                "stream of translation",
                Some(false),
                310.0,
                60.0,
            ),
        ];
        assert_eq!(join_columns(blocks).len(), 2);
    }

    #[test]
    fn blocks_stacked_in_one_column_are_not_column_joined() {
        let blocks = vec![
            placed(
                BlockKind::Paragraph,
                "first without stop",
                Some(true),
                50.0,
                100.0,
            ),
            placed(
                BlockKind::Paragraph,
                "second paragraph",
                Some(true),
                50.0,
                160.0,
            ),
        ];
        assert_eq!(join_columns(blocks).len(), 2);
    }
}
