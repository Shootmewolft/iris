#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use iris_app::BlockRegion;
use iris_domain::document::{BlockKind, Rect};
use iris_domain::library::ExtractedBlock;
use support::{Harness, paragraph};

const PLACED: &str = "A storage engine keeps data on disk and answers queries quickly when asked.";
const UNPLACED: &str = "An index is an additional structure derived from the primary data.";

fn placed(text: &str, rect: Rect) -> ExtractedBlock {
    ExtractedBlock {
        kind: BlockKind::Paragraph,
        text: text.to_owned(),
        rect: Some(rect),
        ocr_confidence: None,
    }
}

#[tokio::test]
async fn each_placed_block_reports_where_it_sits_on_its_page() {
    let harness = Harness::new(
        vec![vec![
            placed(
                PLACED,
                Rect {
                    x: 153.0,
                    y: 198.0,
                    width: 306.0,
                    height: 396.0,
                },
            ),
            paragraph(UNPLACED),
        ]],
        0,
    );
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    let view = harness.iris.open_section(document.id, 0).await.unwrap();

    let regions = harness.iris.page_regions(document.id, 0).await.unwrap();

    assert_eq!(
        regions,
        vec![BlockRegion {
            block_id: view.blocks[0].block.id,
            region: Rect {
                x: 0.25,
                y: 0.25,
                width: 0.5,
                height: 0.5,
            },
        }]
    );
}
