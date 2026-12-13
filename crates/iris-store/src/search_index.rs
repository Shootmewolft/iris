use iris_domain::document::BlockKind;
use iris_domain::language::LanguageCode;
use iris_domain::library::{BlockId, DocumentId};
use iris_domain::ports::{SearchIndex, StoreError};
use iris_domain::search::{
    MatchSide, SearchCandidate, SearchCoverage, SearchQuery, SearchScope, fold, is_searchable,
};
use iris_domain::translation::CacheKey;
use rusqlite::{Connection, OptionalExtension, params};

use crate::SqliteStore;
use crate::codec::{block_kind_label, parse_block_kind};
use crate::error::StoreFailure;

const SIDE_ORIGINAL: i64 = 0;
const SIDE_TRANSLATION: i64 = 1;
const BACKFILL_PENDING: i64 = 0;
const BACKFILL_DONE: i64 = 1;

const UPSERT_BLOCK_SEARCH: &str =
    "INSERT OR REPLACE INTO block_search (block_id, folded) VALUES (?1, ?2)";
const UPSERT_TRANSLATION_SEARCH: &str = "INSERT OR REPLACE INTO translation_search \
    (text_hash, source_lang, target_lang, engine_id, prompt_version, glossary_hash, folded) \
    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)";
const UPSERT_EDIT_SEARCH: &str = "INSERT OR REPLACE INTO edit_search \
    (document_id, text_hash, target_lang, folded) VALUES (?1, ?2, ?3, ?4)";
const SELECT_BACKFILLED: &str = "SELECT backfilled FROM search_state";
const UPDATE_BACKFILLED: &str = "UPDATE search_state SET backfilled = ?1";
const SELECT_ALL_BLOCKS: &str = "SELECT id, kind, source_text FROM blocks";
const SELECT_ALL_TRANSLATIONS: &str = "SELECT text_hash, source_lang, target_lang, engine_id, \
    prompt_version, glossary_hash, text FROM translations";
const SELECT_ALL_EDITS: &str = "SELECT document_id, text_hash, target_lang, text FROM user_edits";
const SELECT_CANDIDATES: &str = "SELECT document_id, section_ordinal, block_id, side FROM ( \
    SELECT b.document_id, b.section_ordinal, b.id AS block_id, ?4 AS side, b.position \
    FROM block_search s JOIN blocks b ON b.id = s.block_id \
    WHERE instr(s.folded, ?1) > 0 AND (?2 IS NULL OR b.document_id = ?2) \
    UNION \
    SELECT b.document_id, b.section_ordinal, b.id, ?5, b.position \
    FROM translation_search t \
    JOIN documents d ON d.source_lang = t.source_lang AND d.target_lang = t.target_lang \
    JOIN blocks b ON b.document_id = d.id AND b.text_hash = t.text_hash \
    WHERE instr(t.folded, ?1) > 0 AND (?2 IS NULL OR d.id = ?2) AND b.kind <> ?6 \
    UNION \
    SELECT b.document_id, b.section_ordinal, b.id, ?5, b.position \
    FROM edit_search e \
    JOIN documents d ON d.id = e.document_id AND d.target_lang = e.target_lang \
    JOIN blocks b ON b.document_id = d.id AND b.text_hash = e.text_hash \
    WHERE instr(e.folded, ?1) > 0 AND (?2 IS NULL OR d.id = ?2) AND b.kind <> ?6 \
    ) ORDER BY document_id, section_ordinal, position, side LIMIT ?3";
const SELECT_COVERAGE: &str = "SELECT \
    (SELECT count(*) FROM sections WHERE extractor_version = ?1 AND (?2 IS NULL OR document_id = ?2)), \
    (SELECT coalesce(sum(section_count), 0) FROM documents WHERE ?2 IS NULL OR id = ?2)";

pub(crate) fn index_block(
    connection: &Connection,
    block_id: i64,
    kind: BlockKind,
    text: &str,
) -> Result<(), StoreFailure> {
    if is_searchable(kind, text) {
        connection
            .prepare_cached(UPSERT_BLOCK_SEARCH)?
            .execute(params![block_id, fold(text)])?;
    }
    Ok(())
}

pub(crate) fn index_translation(
    connection: &Connection,
    key: &CacheKey,
    text: &str,
) -> Result<(), StoreFailure> {
    connection
        .prepare_cached(UPSERT_TRANSLATION_SEARCH)?
        .execute(params![
            &key.text_hash.as_bytes()[..],
            key.pair.source.as_str(),
            key.pair.target.as_str(),
            key.engine_id.as_str(),
            key.prompt_version.0,
            &key.glossary_hash.as_bytes()[..],
            fold(text),
        ])?;
    Ok(())
}

pub(crate) fn index_edit(
    connection: &Connection,
    document_id: DocumentId,
    text_hash: &[u8],
    target: &LanguageCode,
    text: &str,
) -> Result<(), StoreFailure> {
    connection
        .prepare_cached(UPSERT_EDIT_SEARCH)?
        .execute(params![
            document_id.0,
            text_hash,
            target.as_str(),
            fold(text)
        ])?;
    Ok(())
}

pub(crate) fn backfill(connection: &mut Connection) -> Result<(), StoreFailure> {
    let state: Option<i64> = connection
        .query_row(SELECT_BACKFILLED, [], |row| row.get(0))
        .optional()?;
    if state != Some(BACKFILL_PENDING) {
        return Ok(());
    }
    let transaction = connection.transaction()?;
    backfill_blocks(&transaction)?;
    backfill_translations(&transaction)?;
    backfill_edits(&transaction)?;
    transaction.execute(UPDATE_BACKFILLED, params![BACKFILL_DONE])?;
    transaction.commit()?;
    Ok(())
}

fn backfill_blocks(connection: &Connection) -> Result<(), StoreFailure> {
    let rows = connection
        .prepare(SELECT_ALL_BLOCKS)?
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for (id, kind, text) in rows {
        index_block(connection, id, parse_block_kind(&kind)?, &text)?;
    }
    Ok(())
}

type TranslationRow = (Vec<u8>, String, String, String, i64, Vec<u8>, String);

fn backfill_translations(connection: &Connection) -> Result<(), StoreFailure> {
    let rows = connection
        .prepare(SELECT_ALL_TRANSLATIONS)?
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<TranslationRow>>>()?;
    let mut insert = connection.prepare_cached(UPSERT_TRANSLATION_SEARCH)?;
    for (hash, source, target, engine, prompt, glossary, text) in rows {
        insert.execute(params![
            hash,
            source,
            target,
            engine,
            prompt,
            glossary,
            fold(&text)
        ])?;
    }
    Ok(())
}

fn backfill_edits(connection: &Connection) -> Result<(), StoreFailure> {
    let rows = connection
        .prepare(SELECT_ALL_EDITS)?
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, Vec<u8>>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut insert = connection.prepare_cached(UPSERT_EDIT_SEARCH)?;
    for (document_id, hash, target, text) in rows {
        insert.execute(params![document_id, hash, target, fold(&text)])?;
    }
    Ok(())
}

fn side_of(code: i64) -> Result<MatchSide, StoreError> {
    match code {
        SIDE_ORIGINAL => Ok(MatchSide::Original),
        SIDE_TRANSLATION => Ok(MatchSide::Translation),
        _ => Err(StoreError::Corrupt),
    }
}

impl SearchIndex for SqliteStore {
    fn candidates(
        &self,
        scope: SearchScope,
        query: &SearchQuery,
        limit: u32,
    ) -> Result<Vec<SearchCandidate>, StoreError> {
        self.with_connection(|connection| {
            let rows = connection
                .prepare_cached(SELECT_CANDIDATES)?
                .query_map(
                    params![
                        query.folded(),
                        scope.document().map(|id| id.0),
                        limit,
                        SIDE_ORIGINAL,
                        SIDE_TRANSLATION,
                        block_kind_label(BlockKind::Table),
                    ],
                    |row| {
                        Ok((
                            row.get::<_, i64>(0)?,
                            row.get::<_, u32>(1)?,
                            row.get::<_, i64>(2)?,
                            row.get::<_, i64>(3)?,
                        ))
                    },
                )?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(rows
                .into_iter()
                .map(|(document_id, section, block_id, side)| {
                    Ok(SearchCandidate {
                        document_id: DocumentId(document_id),
                        section,
                        block_id: BlockId(block_id),
                        side: side_of(side)?,
                    })
                })
                .collect::<Result<Vec<_>, StoreError>>()?)
        })
    }

    fn coverage(
        &self,
        scope: SearchScope,
        extractor_version: u32,
    ) -> Result<SearchCoverage, StoreError> {
        self.with_connection(|connection| {
            Ok(connection.prepare_cached(SELECT_COVERAGE)?.query_row(
                params![extractor_version, scope.document().map(|id| id.0)],
                |row| {
                    Ok(SearchCoverage {
                        indexed_sections: row.get(0)?,
                        total_sections: row.get(1)?,
                    })
                },
            )?)
        })
    }
}
