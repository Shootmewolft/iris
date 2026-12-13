#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use iris_app::DocumentHealth;
use iris_domain::document::{BlockKind, Rect};
use support::{FAKE_PAGE_SIZE, Harness, paragraph};

const SENTENCE: &str =
    "A storage engine keeps data on disk and answers queries quickly when asked.";

#[tokio::test]
async fn a_damaged_page_is_shown_as_an_image_while_the_rest_stays_readable() {
    let harness = Harness::with_damaged_page(
        vec![vec![paragraph(SENTENCE)], vec![paragraph(SENTENCE)]],
        1,
    );
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();

    let readable = harness.iris.open_section(document.id, 0).await.unwrap();
    let damaged = harness.iris.open_section(document.id, 1).await.unwrap();

    assert_eq!(readable.blocks[0].block.text, SENTENCE);
    assert_eq!(damaged.blocks.len(), 1);
    assert_eq!(damaged.blocks[0].block.kind, BlockKind::Figure);
    assert_eq!(
        damaged.blocks[0].block.rect,
        Some(Rect {
            x: 0.0,
            y: 0.0,
            width: FAKE_PAGE_SIZE.width_pt,
            height: FAKE_PAGE_SIZE.height_pt,
        })
    );
    assert!(
        harness
            .iris
            .figure_image(document.id, 1, damaged.blocks[0].block.id, 400)
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn a_damaged_page_is_reported_and_read_again_once_the_file_can_be_read() {
    let harness = Harness::with_damaged_page(
        vec![vec![paragraph(SENTENCE)], vec![paragraph(SENTENCE)]],
        1,
    );
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.open_section(document.id, 1).await.unwrap();

    assert_eq!(
        harness.iris.document_health(document.id).unwrap(),
        DocumentHealth {
            document_id: document.id,
            scanned: vec![],
            damaged: vec![1],
        }
    );
    assert_eq!(
        harness
            .iris
            .retry_damaged(document.id)
            .await
            .unwrap()
            .damaged,
        vec![1]
    );

    harness.source.repair();
    let health = harness.iris.retry_damaged(document.id).await.unwrap();

    assert_eq!(health.damaged, Vec::<u32>::new());
    let view = harness.iris.open_section(document.id, 1).await.unwrap();
    assert_eq!(view.blocks[0].block.text, SENTENCE);
}
