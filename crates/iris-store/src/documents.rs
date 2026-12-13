use iris_domain::document::TextHash;
use iris_domain::language::LanguageCode;
use iris_domain::library::{
    Block, BlockId, DocumentId, DocumentRecord, ExtractedBlock, NewDocument, SectionCondition,
};
use iris_domain::ports::{DocumentRepo, GlossaryScope, StoreError};
use iris_domain::translation::Timestamp;
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::SqliteStore;
use crate::codec::{
    READ_CONDITION_LABEL, RectColumns, block_kind_label, document_format_label, parse_block_kind,
    parse_content_hash, parse_document_format, parse_language, parse_path, parse_section_condition,
    parse_section_kind, parse_text_hash, path_text, section_condition_label, section_kind_label,
};
use crate::error::StoreFailure;
use crate::glossary::scope_key;

const FIRST_SECTION: u32 = 0;

const UPSERT_DOCUMENT: &str = "INSERT INTO documents \
    (id, content_hash, format, title, path, section_kind, section_count, source_lang, target_lang, opened_at) \
    VALUES ((SELECT MAX(COALESCE((SELECT MAX(id) FROM documents), 0), \
    (SELECT max_id FROM retired_ids WHERE name = 'documents')) + 1), \
    ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9) \
    ON CONFLICT (content_hash) DO UPDATE SET path = excluded.path, opened_at = excluded.opened_at \
    RETURNING id";
const INSERT_INITIAL_STATE: &str = "INSERT INTO document_state (document_id, last_section, updated_at) \
    VALUES (?1, ?2, ?3) ON CONFLICT (document_id) DO NOTHING";
const SELECT_DOCUMENT_BY_ID: &str = "SELECT d.id, d.content_hash, d.format, d.title, d.path, \
    d.section_kind, d.section_count, d.source_lang, d.target_lang, s.last_section, d.opened_at \
    FROM documents d JOIN document_state s ON s.document_id = d.id WHERE d.id = ?1";
const SELECT_DOCUMENTS: &str = "SELECT d.id, d.content_hash, d.format, d.title, d.path, \
    d.section_kind, d.section_count, d.source_lang, d.target_lang, s.last_section, d.opened_at \
    FROM documents d JOIN document_state s ON s.document_id = d.id ORDER BY d.opened_at DESC, d.id DESC";
const SELECT_DOCUMENT_EXISTS: &str = "SELECT id FROM documents WHERE id = ?1";
const UPDATE_POSITION: &str =
    "UPDATE document_state SET last_section = ?2, updated_at = ?3 WHERE document_id = ?1";
const UPDATE_SOURCE_LANG: &str = "UPDATE documents SET source_lang = ?2 WHERE id = ?1";
const DELETE_UNSHARED_TRANSLATIONS: &str = "DELETE FROM translations \
    WHERE text_hash IN (SELECT text_hash FROM blocks WHERE document_id = ?1) \
    AND text_hash NOT IN (SELECT text_hash FROM blocks WHERE document_id <> ?1)";
const DELETE_DOCUMENT_TERMS: &str = "DELETE FROM glossary_terms WHERE scope = ?1";
const DELETE_DOCUMENT: &str = "DELETE FROM documents WHERE id = ?1";
const SELECT_SECTION_VERSION: &str =
    "SELECT extractor_version FROM sections WHERE document_id = ?1 AND ordinal = ?2";
const UPSERT_SECTION: &str = "INSERT INTO sections (document_id, ordinal, extractor_version) \
    VALUES (?1, ?2, ?3) \
    ON CONFLICT (document_id, ordinal) DO UPDATE SET extractor_version = excluded.extractor_version, \
    condition = ?4";
const MARK_SECTION: &str =
    "UPDATE sections SET condition = ?3 WHERE document_id = ?1 AND ordinal = ?2";
const SELECT_SECTION_CONDITIONS: &str = "SELECT ordinal, condition FROM sections \
    WHERE document_id = ?1 AND condition <> ?2 ORDER BY ordinal";
const DELETE_SECTION: &str = "DELETE FROM sections WHERE document_id = ?1 AND ordinal = ?2";
const DELETE_SECTION_BLOCKS: &str =
    "DELETE FROM blocks WHERE document_id = ?1 AND section_ordinal = ?2";
const INSERT_BLOCK: &str = "INSERT INTO blocks \
    (id, document_id, section_ordinal, position, kind, source_text, text_hash, rect_x, rect_y, rect_width, rect_height, ocr_confidence) \
    VALUES ((SELECT MAX(COALESCE((SELECT MAX(id) FROM blocks), 0), \
    (SELECT max_id FROM retired_ids WHERE name = 'blocks')) + 1), \
    ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)";
const SELECT_SECTION_BLOCKS: &str = "SELECT id, position, kind, source_text, text_hash, \
    rect_x, rect_y, rect_width, rect_height, ocr_confidence \
    FROM blocks WHERE document_id = ?1 AND section_ordinal = ?2 ORDER BY position";

struct DocumentRow {
    id: i64,
    content_hash: Vec<u8>,
    format: String,
    title: Option<String>,
    path: String,
    section_kind: String,
    section_count: u32,
    source_lang: Option<String>,
    target_lang: String,
    last_section: u32,
    opened_at: i64,
}

impl DocumentRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            content_hash: row.get(1)?,
            format: row.get(2)?,
            title: row.get(3)?,
            path: row.get(4)?,
            section_kind: row.get(5)?,
            section_count: row.get(6)?,
            source_lang: row.get(7)?,
            target_lang: row.get(8)?,
            last_section: row.get(9)?,
            opened_at: row.get(10)?,
        })
    }

    fn into_record(self) -> Result<DocumentRecord, StoreError> {
        Ok(DocumentRecord {
            id: DocumentId(self.id),
            content_hash: parse_content_hash(self.content_hash)?,
            format: parse_document_format(&self.format)?,
            title: self.title,
            path: parse_path(self.path),
            section_kind: parse_section_kind(&self.section_kind)?,
            section_count: self.section_count,
            source_lang: self
                .source_lang
                .as_deref()
                .map(parse_language)
                .transpose()?,
            target_lang: parse_language(&self.target_lang)?,
            last_section: self.last_section,
            opened_at: Timestamp(self.opened_at),
        })
    }
}

struct BlockRow {
    id: i64,
    position: u32,
    kind: String,
    text: String,
    text_hash: Vec<u8>,
    rect: RectColumns,
    ocr_confidence: Option<f32>,
}

impl BlockRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            position: row.get(1)?,
            kind: row.get(2)?,
            text: row.get(3)?,
            text_hash: row.get(4)?,
            rect: RectColumns {
                x: row.get(5)?,
                y: row.get(6)?,
                width: row.get(7)?,
                height: row.get(8)?,
            },
            ocr_confidence: row.get(9)?,
        })
    }

    fn into_block(self, document_id: DocumentId, section: u32) -> Result<Block, StoreError> {
        Ok(Block {
            id: BlockId(self.id),
            document_id,
            section,
            order: self.position,
            kind: parse_block_kind(&self.kind)?,
            text: self.text,
            text_hash: parse_text_hash(self.text_hash)?,
            rect: self.rect.into_rect()?,
            ocr_confidence: self.ocr_confidence,
        })
    }
}

pub(crate) fn ensure_document(connection: &Connection, id: DocumentId) -> Result<(), StoreFailure> {
    connection
        .prepare_cached(SELECT_DOCUMENT_EXISTS)?
        .query_row(params![id.0], |row| row.get::<_, i64>(0))?;
    Ok(())
}

fn load_document(connection: &Connection, id: DocumentId) -> Result<DocumentRecord, StoreFailure> {
    let row = connection
        .prepare_cached(SELECT_DOCUMENT_BY_ID)?
        .query_row(params![id.0], DocumentRow::read)?;
    Ok(row.into_record()?)
}

fn load_documents(connection: &Connection) -> Result<Vec<DocumentRecord>, StoreFailure> {
    let mut statement = connection.prepare_cached(SELECT_DOCUMENTS)?;
    let rows = statement
        .query_map([], DocumentRow::read)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows
        .into_iter()
        .map(DocumentRow::into_record)
        .collect::<Result<Vec<_>, _>>()?)
}

fn load_section_blocks(
    connection: &Connection,
    id: DocumentId,
    section: u32,
) -> Result<Vec<Block>, StoreFailure> {
    let mut statement = connection.prepare_cached(SELECT_SECTION_BLOCKS)?;
    let rows = statement
        .query_map(params![id.0, section], BlockRow::read)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows
        .into_iter()
        .map(|row| row.into_block(id, section))
        .collect::<Result<Vec<_>, _>>()?)
}

fn require_change(changed: usize) -> Result<(), StoreFailure> {
    if changed == 0 {
        return Err(StoreError::NotFound.into());
    }
    Ok(())
}

impl DocumentRepo for SqliteStore {
    fn upsert_document(&self, document: &NewDocument) -> Result<DocumentRecord, StoreError> {
        self.with_connection(|connection| {
            let transaction = connection.transaction()?;
            let info = &document.info;
            let id: i64 = transaction.prepare_cached(UPSERT_DOCUMENT)?.query_row(
                params![
                    &info.content_hash.as_bytes()[..],
                    document_format_label(info.format),
                    info.title,
                    path_text(&document.path)?,
                    section_kind_label(info.section_kind),
                    info.section_count,
                    document.source_lang.as_ref().map(LanguageCode::as_str),
                    document.target_lang.as_str(),
                    document.opened_at.0,
                ],
                |row| row.get(0),
            )?;
            transaction.execute(
                INSERT_INITIAL_STATE,
                params![id, FIRST_SECTION, document.opened_at.0],
            )?;
            let record = load_document(&transaction, DocumentId(id))?;
            transaction.commit()?;
            Ok(record)
        })
    }

    fn document(&self, id: DocumentId) -> Result<DocumentRecord, StoreError> {
        self.with_connection(|connection| load_document(connection, id))
    }

    fn documents(&self) -> Result<Vec<DocumentRecord>, StoreError> {
        self.with_connection(|connection| load_documents(connection))
    }

    fn save_position(&self, id: DocumentId, section: u32, at: Timestamp) -> Result<(), StoreError> {
        self.with_connection(|connection| {
            require_change(connection.execute(UPDATE_POSITION, params![id.0, section, at.0])?)
        })
    }

    fn set_source_lang(&self, id: DocumentId, lang: &LanguageCode) -> Result<(), StoreError> {
        self.with_connection(|connection| {
            require_change(connection.execute(UPDATE_SOURCE_LANG, params![id.0, lang.as_str()])?)
        })
    }

    fn delete_document(&self, id: DocumentId) -> Result<(), StoreError> {
        self.with_connection(|connection| {
            let transaction = connection.transaction()?;
            ensure_document(&transaction, id)?;
            transaction.execute(DELETE_UNSHARED_TRANSLATIONS, params![id.0])?;
            transaction.execute(
                DELETE_DOCUMENT_TERMS,
                params![scope_key(GlossaryScope::Document(id))],
            )?;
            require_change(transaction.execute(DELETE_DOCUMENT, params![id.0])?)?;
            transaction.commit()?;
            Ok(())
        })
    }

    fn section_blocks(
        &self,
        id: DocumentId,
        section: u32,
        extractor_version: u32,
    ) -> Result<Option<Vec<Block>>, StoreError> {
        self.with_connection(|connection| {
            let stored_version: Option<u32> = connection
                .prepare_cached(SELECT_SECTION_VERSION)?
                .query_row(params![id.0, section], |row| row.get(0))
                .optional()?;
            if stored_version != Some(extractor_version) {
                return Ok(None);
            }
            load_section_blocks(connection, id, section).map(Some)
        })
    }

    fn mark_section(
        &self,
        id: DocumentId,
        section: u32,
        condition: SectionCondition,
    ) -> Result<(), StoreError> {
        self.with_connection(|connection| {
            connection.execute(
                MARK_SECTION,
                params![id.0, section, section_condition_label(condition)],
            )?;
            Ok(())
        })
    }

    fn section_conditions(
        &self,
        id: DocumentId,
    ) -> Result<Vec<(u32, SectionCondition)>, StoreError> {
        self.with_connection(|connection| {
            let mut query = connection.prepare_cached(SELECT_SECTION_CONDITIONS)?;
            let rows = query.query_map(params![id.0, READ_CONDITION_LABEL], |row| {
                Ok((row.get::<_, u32>(0)?, row.get::<_, String>(1)?))
            })?;
            rows.map(|row| {
                let (section, raw) = row?;
                Ok((section, parse_section_condition(&raw)?))
            })
            .collect()
        })
    }

    fn forget_section(&self, id: DocumentId, section: u32) -> Result<(), StoreError> {
        self.with_connection(|connection| {
            connection.execute(DELETE_SECTION, params![id.0, section])?;
            Ok(())
        })
    }

    fn save_section(
        &self,
        id: DocumentId,
        section: u32,
        extractor_version: u32,
        blocks: &[ExtractedBlock],
    ) -> Result<Vec<Block>, StoreError> {
        self.with_connection(|connection| {
            let transaction = connection.transaction()?;
            ensure_document(&transaction, id)?;
            transaction.execute(DELETE_SECTION_BLOCKS, params![id.0, section])?;
            transaction.execute(
                UPSERT_SECTION,
                params![id.0, section, extractor_version, READ_CONDITION_LABEL],
            )?;
            let mut stored = Vec::with_capacity(blocks.len());
            {
                let mut insert = transaction.prepare_cached(INSERT_BLOCK)?;
                for (position, block) in blocks.iter().enumerate() {
                    let order = u32::try_from(position).map_err(|_| StoreError::Backend)?;
                    let text_hash = TextHash::of(&block.text);
                    let rect = RectColumns::of(block.rect);
                    insert.execute(params![
                        id.0,
                        section,
                        order,
                        block_kind_label(block.kind),
                        block.text,
                        &text_hash.as_bytes()[..],
                        rect.x,
                        rect.y,
                        rect.width,
                        rect.height,
                        block.ocr_confidence,
                    ])?;
                    let block_id = transaction.last_insert_rowid();
                    crate::search_index::index_block(
                        &transaction,
                        block_id,
                        block.kind,
                        &block.text,
                    )?;
                    stored.push(Block {
                        id: BlockId(block_id),
                        document_id: id,
                        section,
                        order,
                        kind: block.kind,
                        text: block.text.clone(),
                        text_hash,
                        rect: block.rect,
                        ocr_confidence: block.ocr_confidence,
                    });
                }
            }
            transaction.commit()?;
            Ok(stored)
        })
    }
}
