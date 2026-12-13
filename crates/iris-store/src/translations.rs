use iris_domain::document::TextHash;
use iris_domain::language::{LanguageCode, LanguagePair};
use iris_domain::library::DocumentId;
use iris_domain::ports::{StoreError, TranslationRepo};
use iris_domain::translation::{CacheKey, PromptVersion, StoredTranslation, Timestamp, UserEdit};
use rusqlite::{OptionalExtension, Row, params};

use crate::SqliteStore;
use crate::codec::{parse_engine_id, parse_glossary_hash, parse_tier, tier_label};
use crate::documents::ensure_document;

const SELECT_TRANSLATIONS: &str = "SELECT engine_id, prompt_version, glossary_hash, text, tier, created_at, duration_ms \
    FROM translations WHERE text_hash = ?1 AND source_lang = ?2 AND target_lang = ?3 \
    ORDER BY created_at DESC, engine_id";
const UPSERT_TRANSLATION: &str = "INSERT OR REPLACE INTO translations \
    (text_hash, source_lang, target_lang, engine_id, prompt_version, glossary_hash, text, tier, created_at, duration_ms) \
    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)";
const SELECT_USER_EDIT: &str = "SELECT text, edited_at FROM user_edits \
    WHERE document_id = ?1 AND text_hash = ?2 AND target_lang = ?3";
const UPSERT_USER_EDIT: &str = "INSERT OR REPLACE INTO user_edits \
    (document_id, text_hash, target_lang, text, edited_at) VALUES (?1, ?2, ?3, ?4, ?5)";
const DELETE_DOCUMENT_TRANSLATIONS: &str = "DELETE FROM translations \
    WHERE target_lang = ?2 AND text_hash IN (SELECT text_hash FROM blocks WHERE document_id = ?1)";
const DELETE_USER_EDIT: &str = "DELETE FROM user_edits \
    WHERE document_id = ?1 AND text_hash = ?2 AND target_lang = ?3";

struct TranslationRow {
    engine_id: String,
    prompt_version: u32,
    glossary_hash: Vec<u8>,
    text: String,
    tier: Option<String>,
    created_at: i64,
    duration_ms: i64,
}

impl TranslationRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            engine_id: row.get(0)?,
            prompt_version: row.get(1)?,
            glossary_hash: row.get(2)?,
            text: row.get(3)?,
            tier: row.get(4)?,
            created_at: row.get(5)?,
            duration_ms: row.get(6)?,
        })
    }

    fn into_translation(
        self,
        text_hash: TextHash,
        pair: &LanguagePair,
    ) -> Result<StoredTranslation, StoreError> {
        Ok(StoredTranslation {
            key: CacheKey {
                text_hash,
                pair: pair.clone(),
                engine_id: parse_engine_id(&self.engine_id)?,
                prompt_version: PromptVersion(self.prompt_version),
                glossary_hash: parse_glossary_hash(self.glossary_hash)?,
            },
            text: self.text,
            tier: parse_tier(self.tier.as_deref())?,
            created_at: Timestamp(self.created_at),
            duration_ms: u64::try_from(self.duration_ms).map_err(|_| StoreError::Corrupt)?,
        })
    }
}

impl TranslationRepo for SqliteStore {
    fn translations(
        &self,
        text_hash: &TextHash,
        pair: &LanguagePair,
    ) -> Result<Vec<StoredTranslation>, StoreError> {
        self.with_connection(|connection| {
            let mut statement = connection.prepare_cached(SELECT_TRANSLATIONS)?;
            let rows = statement
                .query_map(
                    params![
                        &text_hash.as_bytes()[..],
                        pair.source.as_str(),
                        pair.target.as_str()
                    ],
                    TranslationRow::read,
                )?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(rows
                .into_iter()
                .map(|row| row.into_translation(*text_hash, pair))
                .collect::<Result<Vec<_>, _>>()?)
        })
    }

    fn save_translation(&self, translation: &StoredTranslation) -> Result<(), StoreError> {
        let duration_ms =
            i64::try_from(translation.duration_ms).map_err(|_| StoreError::Backend)?;
        self.with_connection(|connection| {
            let key = &translation.key;
            connection
                .prepare_cached(UPSERT_TRANSLATION)?
                .execute(params![
                    &key.text_hash.as_bytes()[..],
                    key.pair.source.as_str(),
                    key.pair.target.as_str(),
                    key.engine_id.as_str(),
                    key.prompt_version.0,
                    &key.glossary_hash.as_bytes()[..],
                    translation.text,
                    translation.tier.map(tier_label),
                    translation.created_at.0,
                    duration_ms,
                ])?;
            crate::search_index::index_translation(connection, key, &translation.text)?;
            Ok(())
        })
    }

    fn user_edit(
        &self,
        document_id: DocumentId,
        text_hash: &TextHash,
        target: &LanguageCode,
    ) -> Result<Option<UserEdit>, StoreError> {
        self.with_connection(|connection| {
            let edit = connection
                .prepare_cached(SELECT_USER_EDIT)?
                .query_row(
                    params![document_id.0, &text_hash.as_bytes()[..], target.as_str()],
                    |row| {
                        Ok(UserEdit {
                            text: row.get(0)?,
                            edited_at: Timestamp(row.get(1)?),
                        })
                    },
                )
                .optional()?;
            Ok(edit)
        })
    }

    fn save_user_edit(
        &self,
        document_id: DocumentId,
        text_hash: &TextHash,
        target: &LanguageCode,
        edit: &UserEdit,
    ) -> Result<(), StoreError> {
        self.with_connection(|connection| {
            ensure_document(connection, document_id)?;
            connection
                .prepare_cached(UPSERT_USER_EDIT)?
                .execute(params![
                    document_id.0,
                    &text_hash.as_bytes()[..],
                    target.as_str(),
                    edit.text,
                    edit.edited_at.0,
                ])?;
            crate::search_index::index_edit(
                connection,
                document_id,
                &text_hash.as_bytes()[..],
                target,
                &edit.text,
            )?;
            Ok(())
        })
    }

    fn forget_translations(
        &self,
        document_id: DocumentId,
        target: &LanguageCode,
    ) -> Result<(), StoreError> {
        self.with_connection(|connection| {
            connection.execute(
                DELETE_DOCUMENT_TRANSLATIONS,
                params![document_id.0, target.as_str()],
            )?;
            Ok(())
        })
    }

    fn delete_user_edit(
        &self,
        document_id: DocumentId,
        text_hash: &TextHash,
        target: &LanguageCode,
    ) -> Result<(), StoreError> {
        self.with_connection(|connection| {
            connection
                .prepare_cached(DELETE_USER_EDIT)?
                .execute(params![
                    document_id.0,
                    &text_hash.as_bytes()[..],
                    target.as_str()
                ])?;
            Ok(())
        })
    }
}
