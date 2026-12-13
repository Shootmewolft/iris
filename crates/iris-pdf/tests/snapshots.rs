#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use iris_domain::document::BlockKind;
use serde::Serialize;

const RECT_PRECISION: f32 = 10.0;

#[derive(Serialize)]
struct SnapshotBlock {
    kind: BlockKind,
    text: String,
    rect: Option<[f32; 4]>,
}

fn rounded(value: f32) -> f32 {
    (value * RECT_PRECISION).round() / RECT_PRECISION
}

fn snapshot_document(doc: &str) {
    let Some(source) = common::source() else {
        return;
    };
    snapshot_pages(doc, common::extract_document(&source, doc));
}

fn snapshot_pages(doc: &str, pages: Vec<Vec<iris_domain::library::ExtractedBlock>>) {
    for (page, blocks) in pages.into_iter().enumerate() {
        let snapshot: Vec<SnapshotBlock> = blocks
            .into_iter()
            .map(|block| SnapshotBlock {
                kind: block.kind,
                text: block.text,
                rect: block.rect.map(|rect| {
                    [
                        rounded(rect.x),
                        rounded(rect.y),
                        rounded(rect.width),
                        rounded(rect.height),
                    ]
                }),
            })
            .collect();
        insta::assert_yaml_snapshot!(format!("{doc}_page_{page}"), snapshot);
    }
}

#[test]
fn prose_pages_match_snapshots() {
    snapshot_document("prose");
}

#[test]
fn technical_pages_match_snapshots() {
    snapshot_document("technical");
}

#[test]
fn academic_pages_match_snapshots() {
    snapshot_document("academic");
}

#[test]
fn figures_pages_match_snapshots() {
    let Some(source) = common::source() else {
        return;
    };
    snapshot_pages(
        "figures",
        common::extract_path(&source, &common::figures_pdf()),
    );
}
