#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{Fixture, new_document};
use iris_domain::library::DocumentId;
use iris_domain::notes::{
    BlockAddress, HighlightColor, NewNote, NoteTarget, Span, TextAnchor, TextSide,
};
use iris_domain::ports::{
    BackgroundRepo, BackgroundRequest, BackgroundStatus, DocumentRepo, NoteRepo, StoreError,
};
use iris_domain::translation::Timestamp;
use iris_store::SqliteStore;

fn document_id(fixture: &Fixture, bytes: &[u8]) -> DocumentId {
    fixture
        .store
        .upsert_document(&new_document(bytes, "/a.pdf", 1))
        .unwrap()
        .id
}

fn highlight(document_id: DocumentId, section: u32, order: u32) -> NewNote {
    NewNote {
        document_id,
        block: BlockAddress { section, order },
        target: NoteTarget::Passage {
            anchor: TextAnchor {
                side: TextSide::Original,
                span: Span { start: 4, end: 9 },
                quote: "write".to_owned(),
            },
            color: HighlightColor::Amber,
        },
        text: "check this".to_owned(),
        created_at: Timestamp(10),
    }
}

fn paragraph_note(document_id: DocumentId, section: u32, order: u32) -> NewNote {
    NewNote {
        document_id,
        block: BlockAddress { section, order },
        target: NoteTarget::Paragraph,
        text: "a note on the whole paragraph".to_owned(),
        created_at: Timestamp(11),
    }
}

#[test]
fn saved_notes_are_listed_in_reading_order_after_reopening() {
    let fixture = Fixture::new();
    let id = document_id(&fixture, b"notes");
    let later = fixture.store.save_note(&highlight(id, 3, 1)).unwrap();
    let earlier = fixture.store.save_note(&paragraph_note(id, 1, 4)).unwrap();

    let reopened = SqliteStore::open(&fixture.db_path()).unwrap();
    let notes = reopened.notes(id).unwrap();

    assert_eq!(notes, vec![earlier.clone(), later.clone()]);
    assert_eq!(later.target, highlight(id, 3, 1).target);
    assert_eq!(later.text, "check this");
    assert_eq!(later.updated_at, Timestamp(10));
    assert_eq!(earlier.target, NoteTarget::Paragraph);
}

#[test]
fn notes_belong_to_their_document() {
    let fixture = Fixture::new();
    let first = document_id(&fixture, b"first");
    let second = document_id(&fixture, b"second");
    fixture.store.save_note(&highlight(first, 0, 0)).unwrap();

    assert!(fixture.store.notes(second).unwrap().is_empty());
}

#[test]
fn updating_a_note_changes_text_color_and_time() {
    let fixture = Fixture::new();
    let id = document_id(&fixture, b"update");
    let saved = fixture.store.save_note(&highlight(id, 0, 0)).unwrap();

    let updated = fixture
        .store
        .update_note(
            saved.id,
            "rewritten",
            Some(HighlightColor::Violet),
            Timestamp(99),
        )
        .unwrap();

    assert_eq!(updated.text, "rewritten");
    assert_eq!(updated.updated_at, Timestamp(99));
    assert!(matches!(
        updated.target,
        NoteTarget::Passage {
            color: HighlightColor::Violet,
            ..
        }
    ));
    assert_eq!(fixture.store.notes(id).unwrap(), vec![updated]);
}

#[test]
fn deleting_a_note_removes_it() {
    let fixture = Fixture::new();
    let id = document_id(&fixture, b"delete");
    let saved = fixture.store.save_note(&highlight(id, 0, 0)).unwrap();

    fixture.store.delete_note(saved.id).unwrap();

    assert!(fixture.store.notes(id).unwrap().is_empty());
    assert_eq!(
        fixture.store.delete_note(saved.id),
        Err(StoreError::NotFound)
    );
}

#[test]
fn a_note_for_an_unknown_document_is_rejected() {
    let fixture = Fixture::new();

    assert_eq!(
        fixture.store.save_note(&highlight(DocumentId(404), 0, 0)),
        Err(StoreError::NotFound)
    );
}

#[test]
fn background_requests_persist_with_their_latest_status() {
    let fixture = Fixture::new();
    let id = document_id(&fixture, b"background");
    fixture
        .store
        .save_background_request(&BackgroundRequest {
            document_id: id,
            status: BackgroundStatus::Running,
            requested_at: Timestamp(5),
        })
        .unwrap();
    let paused = BackgroundRequest {
        document_id: id,
        status: BackgroundStatus::Paused,
        requested_at: Timestamp(6),
    };
    fixture.store.save_background_request(&paused).unwrap();

    let reopened = SqliteStore::open(&fixture.db_path()).unwrap();

    assert_eq!(reopened.background_requests().unwrap(), vec![paused]);
}
