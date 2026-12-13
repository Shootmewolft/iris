use crate::blocks::TextBlock;

pub const MIN_GUTTER_RATIO: f32 = 0.5;
pub const GUTTER_MARGIN_RATIO: f32 = 0.3;
const MAX_DEPTH: usize = 16;
const HALF: f32 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Gutter {
    x0: f32,
    x1: f32,
}

impl Gutter {
    fn middle(&self) -> f32 {
        (self.x0 + self.x1) * HALF
    }

    fn crossed_by(&self, block: &TextBlock) -> bool {
        let margin = (self.x1 - self.x0) * GUTTER_MARGIN_RATIO;
        block.bounds.x0 < self.x1 - margin && block.bounds.x1 > self.x0 + margin
    }
}

fn sort_top_down(mut blocks: Vec<TextBlock>) -> Vec<TextBlock> {
    blocks.sort_by(|a, b| {
        a.bounds
            .top
            .total_cmp(&b.bounds.top)
            .then(a.bounds.x0.total_cmp(&b.bounds.x0))
    });
    blocks
}

fn split_bands(blocks: Vec<TextBlock>) -> Vec<Vec<TextBlock>> {
    let mut bands: Vec<Vec<TextBlock>> = Vec::new();
    let mut band_bottom = f32::NEG_INFINITY;
    for block in sort_top_down(blocks) {
        match bands.last_mut() {
            Some(band) if block.bounds.top <= band_bottom => {
                band_bottom = band_bottom.max(block.bounds.bottom);
                band.push(block);
            }
            _ => {
                band_bottom = block.bounds.bottom;
                bands.push(vec![block]);
            }
        }
    }
    bands
}

fn find_gutter(blocks: &[TextBlock], min_width: f32) -> Option<Gutter> {
    if blocks.len() < 2 {
        return None;
    }
    let mut spans: Vec<(f32, f32)> = blocks
        .iter()
        .map(|block| (block.bounds.x0, block.bounds.x1))
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut best: Option<Gutter> = None;
    let mut covered_to = spans.first().map_or(0.0, |span| span.1);
    for span in spans.iter().skip(1) {
        let width = span.0 - covered_to;
        if width >= min_width && best.is_none_or(|gutter| width > gutter.x1 - gutter.x0) {
            best = Some(Gutter {
                x0: covered_to,
                x1: span.0,
            });
        }
        covered_to = covered_to.max(span.1);
    }
    best
}

fn fits(blocks: &[TextBlock], gutter: Option<Gutter>) -> bool {
    gutter.is_some_and(|gutter| blocks.iter().all(|block| !gutter.crossed_by(block)))
}

fn merge_column_bands(bands: Vec<Vec<TextBlock>>, min_width: f32) -> Vec<Vec<TextBlock>> {
    let mut regions: Vec<Vec<TextBlock>> = Vec::new();
    for band in bands {
        if let Some(region) = regions.last_mut() {
            let region_gutter = find_gutter(region, min_width);
            let band_gutter = find_gutter(&band, min_width);
            if fits(&band, region_gutter) || fits(region, band_gutter) {
                region.extend(band);
                continue;
            }
        }
        regions.push(band);
    }
    regions
}

fn order(blocks: Vec<TextBlock>, depth: usize) -> Vec<TextBlock> {
    if blocks.len() <= 1 || depth >= MAX_DEPTH {
        return sort_top_down(blocks);
    }
    let size = crate::lines::dominant(
        blocks
            .iter()
            .filter(|block| block.region.is_none())
            .map(TextBlock::size),
    )
    .unwrap_or_default();
    let min_width = MIN_GUTTER_RATIO * size;
    let mut regions = merge_column_bands(split_bands(blocks), min_width);
    if regions.len() > 1 {
        return regions
            .into_iter()
            .flat_map(|region| order(region, depth + 1))
            .collect();
    }
    let region = regions.pop().unwrap_or_default();
    let Some(gutter) = find_gutter(&region, min_width) else {
        return sort_top_down(region);
    };
    let (left, right): (Vec<TextBlock>, Vec<TextBlock>) = region
        .into_iter()
        .partition(|block| (block.bounds.x0 + block.bounds.x1) * HALF < gutter.middle());
    let mut ordered = order(left, depth + 1);
    ordered.extend(order(right, depth + 1));
    ordered
}

pub fn order_blocks(blocks: Vec<TextBlock>) -> Vec<TextBlock> {
    order(blocks, 0)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::layout::Bounds;
    use crate::lines::Line;
    use crate::lines::tests::{BODY, word_glyphs};

    fn block(label: &str, x0: f32, top: f32, width: f32, height: f32) -> TextBlock {
        let line = Line::from_glyphs(word_glyphs(label, x0, top + BODY, BODY)).unwrap();
        TextBlock {
            lines: vec![line],
            bounds: Bounds {
                x0,
                x1: x0 + width,
                top,
                bottom: top + height,
            },
            region: None,
        }
    }

    fn labels(blocks: &[TextBlock]) -> Vec<String> {
        blocks.iter().map(TextBlock::raw_text).collect()
    }

    const LEFT: f32 = 50.0;
    const RIGHT: f32 = 310.0;
    const COLUMN: f32 = 240.0;
    const FULL: f32 = 500.0;

    #[test]
    fn single_column_reads_top_to_bottom() {
        let blocks = vec![
            block("second", LEFT, 200.0, COLUMN, 50.0),
            block("first", LEFT, 100.0, COLUMN, 50.0),
        ];
        assert_eq!(labels(&order_blocks(blocks)), vec!["first", "second"]);
    }

    #[test]
    fn two_columns_under_full_width_title_read_column_by_column() {
        let blocks = vec![
            block("title", LEFT, 50.0, FULL, 30.0),
            block("right top", RIGHT, 100.0, COLUMN, 80.0),
            block("left top", LEFT, 100.0, COLUMN, 120.0),
            block("right bottom", RIGHT, 190.0, COLUMN, 100.0),
            block("left bottom", LEFT, 230.0, COLUMN, 60.0),
        ];
        assert_eq!(
            labels(&order_blocks(blocks)),
            vec![
                "title",
                "left top",
                "left bottom",
                "right top",
                "right bottom"
            ]
        );
    }

    #[test]
    fn column_blocks_separated_by_a_shared_gap_stay_in_column_order() {
        let blocks = vec![
            block("left a", LEFT, 100.0, COLUMN, 100.0),
            block("right a", RIGHT, 100.0, COLUMN, 50.0),
            block("left b", LEFT, 210.0, COLUMN, 40.0),
            block("right b", RIGHT, 260.0, COLUMN, 40.0),
        ];
        assert_eq!(
            labels(&order_blocks(blocks)),
            vec!["left a", "left b", "right a", "right b"]
        );
    }

    #[test]
    fn slightly_wider_block_in_a_later_band_still_reads_by_column() {
        let blocks = vec![
            block("right first", RIGHT - 1.0, 50.0, COLUMN, 40.0),
            block("left a", LEFT, 100.0, COLUMN, 100.0),
            block("right a", RIGHT, 100.0, COLUMN, 100.0),
            block("left b", LEFT, 210.0, COLUMN + 1.0, 40.0),
            block("right b", RIGHT, 215.0, COLUMN, 40.0),
        ];
        assert_eq!(
            labels(&order_blocks(blocks)),
            vec!["left a", "left b", "right first", "right a", "right b"]
        );
    }

    #[test]
    fn full_width_block_separates_two_column_regions() {
        let blocks = vec![
            block("left one", LEFT, 100.0, COLUMN, 50.0),
            block("right one", RIGHT, 100.0, COLUMN, 50.0),
            block("figure caption", LEFT, 170.0, FULL, 20.0),
            block("left two", LEFT, 210.0, COLUMN, 50.0),
            block("right two", RIGHT, 210.0, COLUMN, 50.0),
        ];
        assert_eq!(
            labels(&order_blocks(blocks)),
            vec![
                "left one",
                "right one",
                "figure caption",
                "left two",
                "right two"
            ]
        );
    }
}
