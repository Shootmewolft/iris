use iris_domain::library::DocumentId;
use iris_domain::notes::{
    BlockAddress, HIGHLIGHT_COLORS, HighlightColor, NewNote, Note, NoteId, NoteTarget, Span,
    TEXT_SIDES, TextAnchor, TextSide,
};
use iris_domain::ports::{
    BackgroundRepo, BackgroundRequest, BackgroundStatus, NoteRepo, StoreError,
};
use iris_domain::translation::Timestamp;
use rusqlite::{Connection, Row, params};

use crate::SqliteStore;
use crate::documents::ensure_document;
use crate::error::StoreFailure;

const TARGET_PARAGRAPH: &str = "paragraph";
const TARGET_PASSAGE: &str = "passage";
const BACKGROUND_STATUSES: [BackgroundStatus; 3] = [
    BackgroundStatus::Running,
    BackgroundStatus::Paused,
    BackgroundStatus::Completed,
];

const NOTE_COLUMNS: &str = "id, document_id, section_ordinal, block_position, target, side, \
    span_start, span_end, quote, color, body, created_at, updated_at";
const INSERT_NOTE: &str = "INSERT INTO notes (document_id, section_ordinal, block_position, \
    target, side, span_start, span_end, quote, color, body, created_at, updated_at) \
    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11) RETURNING id";
const UPDATE_NOTE: &str = "UPDATE notes SET body = ?2, \
    color = CASE WHEN target = ?5 THEN coalesce(?3, color) ELSE color END, updated_at = ?4 \
    WHERE id = ?1";
const DELETE_NOTE: &str = "DELETE FROM notes WHERE id = ?1";
const UPSERT_BACKGROUND: &str = "INSERT INTO background_translations \
    (document_id, status, requested_at) VALUES (?1, ?2, ?3) \
    ON CONFLICT (document_id) DO UPDATE SET status = excluded.status, \
    requested_at = excluded.requested_at";
const SELECT_BACKGROUND: &str = "SELECT document_id, status, requested_at \
    FROM background_translations ORDER BY document_id";

fn select_notes_of_document() -> String {
    format!(
        "SELECT {NOTE_COLUMNS} FROM notes WHERE document_id = ?1 \
         ORDER BY section_ordinal, block_position, coalesce(span_start, -1), id"
    )
}

fn select_note() -> String {
    format!("SELECT {NOTE_COLUMNS} FROM notes WHERE id = ?1")
}

fn color_label(color: HighlightColor) -> &'static str {
    match color {
        HighlightColor::Violet => "violet",
        HighlightColor::Amber => "amber",
        HighlightColor::Gray => "gray",
    }
}

fn side_label(side: TextSide) -> &'static str {
    match side {
        TextSide::Translation => "translation",
        TextSide::Original => "original",
    }
}

fn status_label(status: BackgroundStatus) -> &'static str {
    match status {
        BackgroundStatus::Running => "running",
        BackgroundStatus::Paused => "paused",
        BackgroundStatus::Completed => "completed",
    }
}

fn parse<T: Copy>(all: &[T], label: fn(T) -> &'static str, raw: &str) -> Result<T, StoreError> {
    all.iter()
        .copied()
        .find(|value| label(*value) == raw)
        .ok_or(StoreError::Corrupt)
}

struct NoteRow {
    id: i64,
    document_id: i64,
    section: u32,
    order: u32,
    target: String,
    side: Option<String>,
    span_start: Option<u32>,
    span_end: Option<u32>,
    quote: Option<String>,
    color: Option<String>,
    body: String,
    created_at: i64,
    updated_at: i64,
}

impl NoteRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            document_id: row.get(1)?,
            section: row.get(2)?,
            order: row.get(3)?,
            target: row.get(4)?,
            side: row.get(5)?,
            span_start: row.get(6)?,
            span_end: row.get(7)?,
            quote: row.get(8)?,
            color: row.get(9)?,
            body: row.get(10)?,
            created_at: row.get(11)?,
            updated_at: row.get(12)?,
        })
    }

    fn into_note(self) -> Result<Note, StoreError> {
        let target = match self.target.as_str() {
            TARGET_PARAGRAPH => NoteTarget::Paragraph,
            TARGET_PASSAGE => {
                let (Some(side), Some(start), Some(end), Some(quote), Some(color)) = (
                    self.side,
                    self.span_start,
                    self.span_end,
                    self.quote,
                    self.color,
                ) else {
                    return Err(StoreError::Corrupt);
                };
                NoteTarget::Passage {
                    anchor: TextAnchor {
                        side: parse(&TEXT_SIDES, side_label, &side)?,
                        span: Span { start, end },
                        quote,
                    },
                    color: parse(&HIGHLIGHT_COLORS, color_label, &color)?,
                }
            }
            _ => return Err(StoreError::Corrupt),
        };
        Ok(Note {
            id: NoteId(self.id),
            document_id: DocumentId(self.document_id),
            block: BlockAddress {
                section: self.section,
                order: self.order,
            },
            target,
            text: self.body,
            created_at: Timestamp(self.created_at),
            updated_at: Timestamp(self.updated_at),
        })
    }
}

fn load_note(connection: &Connection, id: NoteId) -> Result<Note, StoreFailure> {
    let row = connection
        .prepare_cached(&select_note())?
        .query_row(params![id.0], NoteRow::read)?;
    Ok(row.into_note()?)
}

fn require_change(changed: usize) -> Result<(), StoreFailure> {
    if changed == 0 {
        return Err(StoreError::NotFound.into());
    }
    Ok(())
}

impl NoteRepo for SqliteStore {
    fn notes(&self, document_id: DocumentId) -> Result<Vec<Note>, StoreError> {
        self.with_connection(|connection| {
            let rows = connection
                .prepare_cached(&select_notes_of_document())?
                .query_map(params![document_id.0], NoteRow::read)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(rows
                .into_iter()
                .map(NoteRow::into_note)
                .collect::<Result<Vec<_>, _>>()?)
        })
    }

    fn save_note(&self, note: &NewNote) -> Result<Note, StoreError> {
        self.with_connection(|connection| {
            let transaction = connection.transaction()?;
            ensure_document(&transaction, note.document_id)?;
            let (target, anchor, color) = match &note.target {
                NoteTarget::Paragraph => (TARGET_PARAGRAPH, None, None),
                NoteTarget::Passage { anchor, color } => {
                    (TARGET_PASSAGE, Some(anchor), Some(color_label(*color)))
                }
            };
            let id: i64 = transaction.prepare_cached(INSERT_NOTE)?.query_row(
                params![
                    note.document_id.0,
                    note.block.section,
                    note.block.order,
                    target,
                    anchor.map(|anchor| side_label(anchor.side)),
                    anchor.map(|anchor| anchor.span.start),
                    anchor.map(|anchor| anchor.span.end),
                    anchor.map(|anchor| anchor.quote.as_str()),
                    color,
                    note.text,
                    note.created_at.0,
                ],
                |row| row.get(0),
            )?;
            let saved = load_note(&transaction, NoteId(id))?;
            transaction.commit()?;
            Ok(saved)
        })
    }

    fn update_note(
        &self,
        id: NoteId,
        text: &str,
        color: Option<HighlightColor>,
        at: Timestamp,
    ) -> Result<Note, StoreError> {
        self.with_connection(|connection| {
            require_change(connection.prepare_cached(UPDATE_NOTE)?.execute(params![
                id.0,
                text,
                color.map(color_label),
                at.0,
                TARGET_PASSAGE,
            ])?)?;
            load_note(connection, id)
        })
    }

    fn delete_note(&self, id: NoteId) -> Result<(), StoreError> {
        self.with_connection(|connection| {
            require_change(
                connection
                    .prepare_cached(DELETE_NOTE)?
                    .execute(params![id.0])?,
            )
        })
    }
}

impl BackgroundRepo for SqliteStore {
    fn background_requests(&self) -> Result<Vec<BackgroundRequest>, StoreError> {
        self.with_connection(|connection| {
            let rows = connection
                .prepare_cached(SELECT_BACKGROUND)?
                .query_map([], |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, i64>(2)?,
                    ))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(rows
                .into_iter()
                .map(|(document_id, status, requested_at)| {
                    Ok(BackgroundRequest {
                        document_id: DocumentId(document_id),
                        status: parse(&BACKGROUND_STATUSES, status_label, &status)?,
                        requested_at: Timestamp(requested_at),
                    })
                })
                .collect::<Result<Vec<_>, StoreError>>()?)
        })
    }

    fn save_background_request(&self, request: &BackgroundRequest) -> Result<(), StoreError> {
        self.with_connection(|connection| {
            ensure_document(connection, request.document_id)?;
            connection
                .prepare_cached(UPSERT_BACKGROUND)?
                .execute(params![
                    request.document_id.0,
                    status_label(request.status),
                    request.requested_at.0,
                ])?;
            Ok(())
        })
    }
}
