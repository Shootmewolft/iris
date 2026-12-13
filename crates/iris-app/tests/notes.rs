#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use iris_app::AppError;
use iris_app::notes::{DraftTarget, NoteDraft, NotesError, Placement};
use iris_domain::library::{BlockId, DocumentId, ExtractedBlock};
use iris_domain::notes::{HighlightColor, NoteId, NoteTarget, Span, TextSide};
use support::{Harness, paragraph};

const FIRST: &str = "A storage engine keeps data on disk and answers queries quickly.";
const SECOND: &str = "Every write is appended to the end of a log file.";
const FIRST_EDIT: &str = "Un motor de almacenamiento guarda los datos en disco.";

fn book() -> Vec<Vec<ExtractedBlock>> {
    vec![
        vec![paragraph(FIRST), paragraph(SECOND)],
        vec![paragraph(SECOND)],
    ]
}

async fn opened() -> (Harness, DocumentId, Vec<BlockId>) {
    let harness = Harness::new(book(), 0);
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    let view = harness.iris.open_section(document.id, 0).await.unwrap();
    let ids = view.blocks.iter().map(|block| block.block.id).collect();
    (harness, document.id, ids)
}

fn passage(block_id: BlockId, side: TextSide, start: u32, end: u32, quote: &str) -> NoteDraft {
    NoteDraft {
        section: 0,
        block_id,
        target: DraftTarget::Passage {
            side,
            span: Span { start, end },
            quote: quote.to_owned(),
            color: HighlightColor::Amber,
        },
        text: String::new(),
    }
}

#[tokio::test]
async fn highlight_on_the_original_is_anchored_exactly() {
    let (harness, id, blocks) = opened().await;

    let view = harness
        .iris
        .add_note(
            id,
            passage(blocks[0], TextSide::Original, 2, 16, "storage engine"),
        )
        .await
        .unwrap();

    assert_eq!(view.block_id, Some(blocks[0]));
    assert_eq!(
        view.placement,
        Placement::Anchored {
            side: TextSide::Original,
            span: Span { start: 2, end: 16 },
            moved: false
        }
    );
    assert_eq!(harness.iris.document_notes(id).await.unwrap(), vec![view]);
}

#[tokio::test]
async fn highlight_on_the_translation_follows_its_quote_after_the_text_changes() {
    let (harness, id, blocks) = opened().await;
    harness
        .iris
        .edit_block(id, 0, blocks[0], FIRST_EDIT.to_owned())
        .await
        .unwrap();
    harness
        .iris
        .add_note(id, passage(blocks[0], TextSide::Translation, 3, 8, "motor"))
        .await
        .unwrap();

    harness
        .iris
        .edit_block(
            id,
            0,
            blocks[0],
            "Hoy un motor de almacenamiento guarda datos.".to_owned(),
        )
        .await
        .unwrap();
    let notes = harness.iris.section_notes(id, 0).await.unwrap();

    assert_eq!(
        notes[0].placement,
        Placement::Anchored {
            side: TextSide::Translation,
            span: Span { start: 7, end: 12 },
            moved: true
        }
    );
}

#[tokio::test]
async fn highlight_whose_quote_disappeared_stays_listed_as_orphaned() {
    let (harness, id, blocks) = opened().await;
    harness
        .iris
        .edit_block(id, 0, blocks[0], FIRST_EDIT.to_owned())
        .await
        .unwrap();
    harness
        .iris
        .add_note(id, passage(blocks[0], TextSide::Translation, 3, 8, "motor"))
        .await
        .unwrap();

    harness
        .iris
        .edit_block(id, 0, blocks[0], "Una máquina guarda datos.".to_owned())
        .await
        .unwrap();
    let notes = harness.iris.document_notes(id).await.unwrap();

    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].placement, Placement::Orphaned);
    assert!(matches!(
        &notes[0].note.target,
        NoteTarget::Passage { anchor, .. } if anchor.quote == "motor"
    ));
}

#[tokio::test]
async fn highlight_on_an_untranslated_paragraph_translation_is_rejected() {
    let (harness, id, blocks) = opened().await;

    assert_eq!(
        harness
            .iris
            .add_note(
                id,
                passage(blocks[0], TextSide::Translation, 2, 9, "storage")
            )
            .await,
        Err(NotesError::InvalidSelection)
    );
}

#[tokio::test]
async fn selection_that_does_not_match_the_paragraph_is_rejected() {
    let (harness, id, blocks) = opened().await;

    assert_eq!(
        harness
            .iris
            .add_note(id, passage(blocks[0], TextSide::Original, 0, 5, "absent"))
            .await,
        Err(NotesError::InvalidSelection)
    );
}

#[tokio::test]
async fn paragraph_note_needs_text_and_is_listed_with_an_excerpt() {
    let (harness, id, blocks) = opened().await;
    let empty = NoteDraft {
        section: 0,
        block_id: blocks[1],
        target: DraftTarget::Paragraph,
        text: "   ".to_owned(),
    };
    assert_eq!(
        harness.iris.add_note(id, empty.clone()).await,
        Err(NotesError::EmptyNote)
    );

    let view = harness
        .iris
        .add_note(
            id,
            NoteDraft {
                text: " Review the log format. ".to_owned(),
                ..empty
            },
        )
        .await
        .unwrap();

    assert_eq!(view.note.text, "Review the log format.");
    assert_eq!(view.placement, Placement::Paragraph);
    assert_eq!(view.excerpt.as_deref(), Some(SECOND));
}

#[tokio::test]
async fn notes_are_listed_in_reading_order_across_pages() {
    let (harness, id, blocks) = opened().await;
    let second_page = harness.iris.open_section(id, 1).await.unwrap();
    let later = NoteDraft {
        section: 1,
        block_id: second_page.blocks[0].block.id,
        target: DraftTarget::Paragraph,
        text: "page two".to_owned(),
    };
    harness.iris.add_note(id, later).await.unwrap();
    harness
        .iris
        .add_note(id, passage(blocks[1], TextSide::Original, 0, 5, "Every"))
        .await
        .unwrap();

    let notes = harness.iris.document_notes(id).await.unwrap();

    assert_eq!(
        notes
            .iter()
            .map(|view| view.note.block.section)
            .collect::<Vec<_>>(),
        vec![0, 1]
    );
    assert_eq!(harness.iris.section_notes(id, 1).await.unwrap().len(), 1);
}

#[tokio::test]
async fn updating_and_deleting_a_note() {
    let (harness, id, blocks) = opened().await;
    let view = harness
        .iris
        .add_note(id, passage(blocks[1], TextSide::Original, 0, 5, "Every"))
        .await
        .unwrap();

    let updated = harness
        .iris
        .update_note(
            id,
            view.note.id,
            "important".to_owned(),
            Some(HighlightColor::Violet),
        )
        .await
        .unwrap();
    assert_eq!(updated.note.text, "important");
    assert!(matches!(
        updated.note.target,
        NoteTarget::Passage {
            color: HighlightColor::Violet,
            ..
        }
    ));

    harness.iris.delete_note(id, view.note.id).await.unwrap();
    assert!(harness.iris.document_notes(id).await.unwrap().is_empty());
}

#[tokio::test]
async fn notes_of_another_document_cannot_be_changed() {
    let (harness, id, blocks) = opened().await;
    let view = harness
        .iris
        .add_note(id, passage(blocks[1], TextSide::Original, 0, 5, "Every"))
        .await
        .unwrap();

    assert_eq!(
        harness.iris.delete_note(DocumentId(77), view.note.id).await,
        Err(NotesError::App(AppError::Store(
            iris_domain::ports::StoreError::NotFound
        )))
    );
    assert_eq!(
        harness.iris.delete_note(id, NoteId(999)).await,
        Err(NotesError::NoteNotFound)
    );
}
