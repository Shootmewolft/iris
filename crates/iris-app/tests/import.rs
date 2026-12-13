#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use iris_domain::document::Rect;
use iris_domain::events::DomainEvent;
use iris_domain::library::ImportStage;
use support::{FAKE_PAGE_SIZE, Harness, figure, paragraph};

const SENTENCE: &str = "A storage engine keeps data on disk and answers queries quickly, even when the machine restarts unexpectedly.";

fn pages(count: usize) -> Vec<Vec<iris_domain::library::ExtractedBlock>> {
    (0..count).map(|_| vec![paragraph(SENTENCE)]).collect()
}

fn import_stages(events: &[DomainEvent]) -> Vec<ImportStage> {
    events
        .iter()
        .filter_map(|event| match event {
            DomainEvent::DocumentImport { stage, .. } => Some(*stage),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn opening_a_new_document_reports_its_sections_and_each_sampled_page() {
    let mut harness = Harness::new(pages(5), 0);

    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    let events = harness.drain().await;

    assert_eq!(
        import_stages(&events),
        vec![
            ImportStage::Opened { sections: 5 },
            ImportStage::Reading {
                section: 0,
                sample: 3
            },
            ImportStage::Reading {
                section: 1,
                sample: 3
            },
            ImportStage::Reading {
                section: 2,
                sample: 3
            },
            ImportStage::Scanned {
                scanned: 0,
                sample: 3
            },
        ]
    );
    assert!(events.iter().all(|event| match event {
        DomainEvent::DocumentImport { document_id, .. } => *document_id == document.id,
        _ => true,
    }));
}

#[tokio::test]
async fn reopening_a_known_document_only_reports_that_it_opened() {
    let mut harness = Harness::new(pages(2), 0);
    harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.drain().await;

    harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();

    assert_eq!(
        import_stages(&harness.drain().await),
        vec![ImportStage::Opened { sections: 2 }]
    );
}

#[tokio::test]
async fn opening_a_document_counts_the_scanned_pages_among_the_sampled_ones() {
    let scan = vec![figure(Some(Rect {
        x: 0.0,
        y: 0.0,
        width: FAKE_PAGE_SIZE.width_pt,
        height: FAKE_PAGE_SIZE.height_pt,
    }))];
    let mut harness = Harness::new(
        vec![
            scan.clone(),
            vec![paragraph(SENTENCE)],
            scan,
            vec![paragraph(SENTENCE)],
        ],
        0,
    );

    harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    let events = harness.drain().await;

    assert_eq!(
        import_stages(&events).last(),
        Some(&ImportStage::Scanned {
            scanned: 2,
            sample: 3
        })
    );
    let document = harness.iris.library().unwrap()[0].clone();
    assert_eq!(
        harness.iris.library_health().unwrap(),
        vec![iris_app::DocumentHealth {
            document_id: document.id,
            scanned: vec![0, 2],
            damaged: vec![],
        }]
    );
}
