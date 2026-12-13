use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use iris_domain::document::{BlockKind, Rect};
use iris_domain::library::ExtractedBlock;

use crate::blocks::{TextBlock, group_blocks};
use crate::classify::{ClassifiedBlock, PageContext, classify_blocks, references_state_after};
use crate::clean::{HyphenVocabulary, clean_code, clean_prose};
use crate::columns::order_blocks;
use crate::figures::{detect_figures, horizontal_rules};
use crate::join::{append, find_continuation, join_columns};
use crate::layout::{Graphic, PageGlyphs};
use crate::lines::{dominant, group_lines};
use crate::running::{PageLines, remove_running_lines};
use crate::tables::{DetectedTable, detect_tables};

pub const NEIGHBOUR_RADIUS: u32 = 2;
pub const REFERENCE_LOOKBACK: u32 = 2;

pub trait PageProvider {
    fn page_count(&self) -> u32;
    fn page(&mut self, index: u32) -> PageGlyphs;
}

struct PreparedPage {
    lines: PageLines,
    graphics: Vec<Graphic>,
    area: f32,
    prose_sizes: Vec<f32>,
    fallback_size: f32,
}

fn prepare(page: &PageGlyphs) -> PreparedPage {
    PreparedPage {
        lines: PageLines {
            height: page.height,
            lines: group_lines(&page.glyphs),
        },
        graphics: page.graphics.clone(),
        area: page.width * page.height,
        prose_sizes: page
            .glyphs
            .iter()
            .filter(|glyph| !glyph.font.monospace)
            .map(|glyph| glyph.size)
            .collect(),
        fallback_size: dominant(page.glyphs.iter().map(|glyph| glyph.size)).unwrap_or_default(),
    }
}

struct Analyzer<'a> {
    provider: &'a mut dyn PageProvider,
    count: u32,
    prepared: BTreeMap<u32, PreparedPage>,
}

impl Analyzer<'_> {
    fn window(&self, index: u32) -> RangeInclusive<u32> {
        let first = index.saturating_sub(NEIGHBOUR_RADIUS);
        let last = index
            .saturating_add(NEIGHBOUR_RADIUS)
            .min(self.count.saturating_sub(1));
        first..=last
    }

    fn prepare_window(&mut self, index: u32) {
        for page in self.window(index) {
            if !self.prepared.contains_key(&page) {
                let glyphs = self.provider.page(page);
                self.prepared.insert(page, prepare(&glyphs));
            }
        }
    }

    fn classified(&mut self, index: u32, in_references: bool) -> Vec<ClassifiedBlock> {
        self.prepare_window(index);
        let Some(target) = self.prepared.get(&index) else {
            return Vec::new();
        };
        let neighbours: Vec<&PageLines> = self
            .window(index)
            .filter(|page| *page != index)
            .filter_map(|page| self.prepared.get(&page).map(|prepared| &prepared.lines))
            .collect();
        let lines = remove_running_lines(&target.lines, &neighbours);
        let (figures, lines) = detect_figures(&target.graphics, lines, target.area);
        let (tables, lines) = detect_tables(lines, &horizontal_rules(&target.graphics));
        let mut blocks = group_blocks(lines);
        blocks.extend(
            figures
                .into_iter()
                .map(|bounds| TextBlock::region(bounds, BlockKind::Figure, String::new())),
        );
        blocks.extend(tables.into_iter().map(table_region));
        let blocks = order_blocks(blocks);
        let body_size = dominant(
            self.window(index)
                .filter_map(|page| self.prepared.get(&page))
                .flat_map(|page| page.prose_sizes.iter().copied()),
        )
        .unwrap_or(target.fallback_size);
        let context = PageContext {
            body_size,
            in_references,
        };
        join_columns(classify_blocks(blocks, context))
    }

    fn references_seed(&mut self, index: u32) -> bool {
        for back in 1..=REFERENCE_LOOKBACK.min(index) {
            let blocks = self.classified(index - back, false);
            if let Some(state) = references_state_after(&blocks) {
                return state;
            }
        }
        false
    }

    fn analyzed(&mut self, index: u32) -> Vec<ClassifiedBlock> {
        let seed = self.references_seed(index);
        self.classified(index, seed)
    }
}

fn table_region(table: DetectedTable) -> TextBlock {
    match table.grid {
        Some(grid) => TextBlock::region(table.bounds, BlockKind::Table, grid.to_json()),
        None => TextBlock::region(table.bounds, BlockKind::Figure, String::new()),
    }
}

fn to_rect(block: &ClassifiedBlock) -> Rect {
    Rect {
        x: block.bounds.x0,
        y: block.bounds.top,
        width: block.bounds.width(),
        height: block.bounds.height(),
    }
}

fn finish(blocks: Vec<ClassifiedBlock>) -> Vec<ExtractedBlock> {
    let vocabulary = HyphenVocabulary::from_texts(blocks.iter().map(|block| block.text.as_str()));
    blocks
        .iter()
        .filter_map(|block| {
            let text = match block.kind {
                BlockKind::Code => clean_code(&block.text),
                BlockKind::Table | BlockKind::Figure => block.text.clone(),
                _ => clean_prose(&block.text, &vocabulary),
            };
            (!text.is_empty() || block.kind == BlockKind::Figure).then(|| ExtractedBlock {
                kind: block.kind,
                text,
                rect: Some(to_rect(block)),
                ocr_confidence: None,
            })
        })
        .collect()
}

pub fn extract_page(provider: &mut dyn PageProvider, section: u32) -> Vec<ExtractedBlock> {
    let count = provider.page_count();
    if section >= count {
        return Vec::new();
    }
    let mut analyzer = Analyzer {
        provider,
        count,
        prepared: BTreeMap::new(),
    };
    let mut current = analyzer.analyzed(section);
    let continued_from_previous = match section.checked_sub(1) {
        Some(previous) => {
            let previous_blocks = analyzer.analyzed(previous);
            find_continuation(&previous_blocks, &current).map(|found| found.source)
        }
        None => None,
    };
    if section + 1 < count {
        let next_blocks = analyzer.analyzed(section + 1);
        if let Some(found) = find_continuation(&current, &next_blocks) {
            append(&mut current[found.target], &next_blocks[found.source]);
        }
    }
    if let Some(source) = continued_from_previous {
        current.remove(source);
    }
    finish(current)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::layout::{Bounds, FontTraits, Glyph, Graphic, GraphicKind};
    use crate::lines::tests::word_glyphs;
    use iris_domain::table::TableGrid;

    const HEIGHT: f32 = 600.0;
    const WIDTH: f32 = 400.0;
    const LEFT: f32 = 50.0;
    const INDENT: f32 = 15.0;
    const LEADING: f32 = 12.0;
    const BODY: f32 = 10.0;
    const CODE: f32 = 9.0;

    struct FakePages(Vec<PageGlyphs>);

    impl PageProvider for FakePages {
        fn page_count(&self) -> u32 {
            u32::try_from(self.0.len()).unwrap()
        }

        fn page(&mut self, index: u32) -> PageGlyphs {
            self.0[usize::try_from(index).unwrap()].clone()
        }
    }

    fn page(rows: Vec<Vec<Glyph>>) -> PageGlyphs {
        PageGlyphs {
            width: WIDTH,
            height: HEIGHT,
            glyphs: rows.into_iter().flatten().collect(),
            graphics: Vec::new(),
        }
    }

    fn prose_row(text: &str, indented: bool, row: u8) -> Vec<Glyph> {
        let x = if indented { LEFT + INDENT } else { LEFT };
        word_glyphs(text, x, 100.0 + LEADING * f32::from(row), BODY)
    }

    fn code_row(text: &str, row: u8) -> Vec<Glyph> {
        word_glyphs(text, LEFT, 100.0 + LEADING * f32::from(row), CODE)
            .into_iter()
            .map(|glyph| Glyph {
                font: FontTraits {
                    monospace: true,
                    ..FontTraits::default()
                },
                ..glyph
            })
            .collect()
    }

    fn texts(blocks: &[ExtractedBlock]) -> Vec<(BlockKind, String)> {
        blocks
            .iter()
            .map(|block| (block.kind, block.text.clone()))
            .collect()
    }

    fn two_pages_with_split_paragraph() -> FakePages {
        FakePages(vec![
            page(vec![
                prose_row("Her entries had grown", true, 0),
                prose_row("shorter and less careful with", false, 1),
            ]),
            page(vec![
                prose_row("every passing season.", false, 0),
                prose_row("She found the first one", true, 1),
                prose_row("in the spring.", false, 2),
            ]),
        ])
    }

    #[test]
    fn continuation_is_appended_to_the_page_where_the_paragraph_starts() {
        let mut pages = two_pages_with_split_paragraph();
        assert_eq!(
            texts(&extract_page(&mut pages, 0)),
            vec![(
                BlockKind::Paragraph,
                "Her entries had grown shorter and less careful with every passing season."
                    .to_string()
            )]
        );
    }

    #[test]
    fn continuation_is_dropped_from_the_page_where_it_ends() {
        let mut pages = two_pages_with_split_paragraph();
        assert_eq!(
            texts(&extract_page(&mut pages, 1)),
            vec![(
                BlockKind::Paragraph,
                "She found the first one in the spring.".to_string()
            )]
        );
    }

    #[test]
    fn body_size_comes_from_neighbouring_prose_on_code_heavy_pages() {
        let prose_page = page(
            (0..12)
                .map(|row| prose_row("plain body text of the chapter", false, row))
                .collect(),
        );
        let code_page = page(vec![
            code_row("fn main() { let value = compute(); }", 0),
            code_row("fn compute() -> u32 { 41 + 1 }", 1),
            code_row("fn other() -> u32 { 40 + 2 }", 2),
            prose_row("See Chapter 5.", true, 5),
        ]);
        let mut pages = FakePages(vec![prose_page, code_page]);
        let kinds: Vec<BlockKind> = extract_page(&mut pages, 1)
            .iter()
            .map(|block| block.kind)
            .collect();
        assert_eq!(kinds, vec![BlockKind::Code, BlockKind::Paragraph]);
    }

    fn cell_row(cells: &[(&str, f32)], row: u8) -> Vec<Glyph> {
        cells
            .iter()
            .flat_map(|(text, x)| word_glyphs(text, *x, 100.0 + LEADING * f32::from(row), BODY))
            .collect()
    }

    fn table_page(spanning: bool) -> PageGlyphs {
        let last_row = if spanning {
            cell_row(&[("One merged cell across both columns", LEFT + 40.0)], 4)
        } else {
            cell_row(&[("B-tree", LEFT), ("145", LEFT + 200.0)], 4)
        };
        page(vec![
            prose_row("Results are below.", false, 0),
            cell_row(&[("Design", LEFT), ("Writes", LEFT + 200.0)], 2),
            cell_row(&[("Plain log", LEFT), ("410", LEFT + 200.0)], 3),
            last_row,
            cell_row(&[("Hash index", LEFT), ("395", LEFT + 200.0)], 5),
            prose_row("The plain log wins the race.", false, 9),
        ])
    }

    #[test]
    fn aligned_cells_come_out_as_one_table_block_holding_the_grid() {
        let mut pages = FakePages(vec![table_page(false)]);
        let blocks = extract_page(&mut pages, 0);
        let kinds: Vec<BlockKind> = blocks.iter().map(|block| block.kind).collect();
        assert_eq!(
            kinds,
            vec![BlockKind::Paragraph, BlockKind::Table, BlockKind::Paragraph]
        );
        let grid = TableGrid::from_json(&blocks[1].text).unwrap();
        assert_eq!(grid.rows.len(), 4);
        assert_eq!(grid.rows[1][0].text, "Plain log");
        assert_eq!(grid.rows[3][1].text, "395");
    }

    #[test]
    fn a_table_without_a_confident_grid_comes_out_as_a_figure_block() {
        let mut pages = FakePages(vec![table_page(true)]);
        let blocks = extract_page(&mut pages, 0);
        assert_eq!(blocks[1].kind, BlockKind::Figure);
        assert_eq!(blocks[1].text, "");
        assert_eq!(blocks[1].rect.unwrap().x, LEFT);
        assert_eq!(blocks.len(), 3);
    }

    #[test]
    fn an_image_comes_out_as_a_figure_block_before_its_caption() {
        let image = Bounds {
            x0: LEFT,
            x1: LEFT + 200.0,
            top: 120.0,
            bottom: 220.0,
        };
        let mut figure_page = page(vec![
            prose_row("A picture follows.", false, 0),
            prose_row("Figure 1. The picture.", false, 11),
        ]);
        figure_page.graphics = vec![Graphic {
            kind: GraphicKind::Image,
            bounds: image,
        }];
        let mut pages = FakePages(vec![figure_page]);
        let blocks = extract_page(&mut pages, 0);
        assert_eq!(
            texts(&blocks),
            vec![
                (BlockKind::Paragraph, "A picture follows.".to_string()),
                (BlockKind::Figure, String::new()),
                (BlockKind::Caption, "Figure 1. The picture.".to_string()),
            ]
        );
        assert_eq!(
            blocks[1].rect,
            Some(Rect {
                x: LEFT,
                y: 120.0,
                width: 200.0,
                height: 100.0
            })
        );
    }

    #[test]
    fn rects_use_top_left_points() {
        let mut pages = FakePages(vec![page(vec![prose_row("Alone.", false, 0)])]);
        let rect = extract_page(&mut pages, 0)[0].rect.unwrap();
        assert_eq!(rect.x, LEFT);
        assert_eq!(rect.y, 100.0 - BODY * 0.8);
        assert_eq!(rect.height, BODY);
    }
}
