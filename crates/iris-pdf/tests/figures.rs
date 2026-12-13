#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use iris_domain::document::BlockKind;
use iris_domain::library::ExtractedBlock;

const TEXT_WIDTH_PT: f32 = 381.6;
const IMAGE_WIDTH_SHARE: f32 = 0.6;
const IMAGE_ASPECT: f32 = 0.5;
const TOLERANCE_PT: f32 = 1.0;

fn first_page() -> Option<Vec<ExtractedBlock>> {
    let source = common::source()?;
    common::extract_path(&source, &common::figures_pdf())
        .into_iter()
        .next()
}

#[test]
fn embedded_image_comes_out_as_a_figure_followed_by_its_caption() {
    let Some(blocks) = first_page() else {
        return;
    };
    let figure = blocks
        .iter()
        .position(|block| block.kind == BlockKind::Figure)
        .unwrap();
    assert_eq!(blocks[figure].text, "");
    assert_eq!(blocks[figure + 1].kind, BlockKind::Caption);
    assert!(blocks[figure + 1].text.starts_with("Figure 4-1."));
    let rect = blocks[figure].rect.unwrap();
    assert!((rect.width - TEXT_WIDTH_PT * IMAGE_WIDTH_SHARE).abs() <= TOLERANCE_PT);
    assert!((rect.height - rect.width * IMAGE_ASPECT).abs() <= TOLERANCE_PT);
}

#[test]
fn table_with_a_row_spanning_every_column_falls_back_to_a_figure() {
    let Some(blocks) = first_page() else {
        return;
    };
    let caption = blocks
        .iter()
        .position(|block| block.text.starts_with("Table 4-1."))
        .unwrap();
    assert_eq!(blocks[caption + 1].kind, BlockKind::Figure);
    assert!(blocks.iter().all(|block| block.kind != BlockKind::Table));
    assert!(
        blocks
            .iter()
            .all(|block| !block.text.contains("Scan old segments")
                && !block.text.contains("Merging happens entirely"))
    );
}
