use iris_domain::glossary::{GlossaryTerm, Rendering};
use iris_domain::language::LanguagePair;
use iris_domain::ports::{GlossaryRepo, GlossaryScope, StoreError};
use rusqlite::{Row, params};

use crate::SqliteStore;
use crate::documents::ensure_document;

const GLOBAL_SCOPE: &str = "global";
const RENDERING_TRANSLATE: &str = "translate";
const RENDERING_KEEP_ORIGINAL: &str = "keep_original";

const SELECT_TERMS: &str = "SELECT term, rendering, translation FROM glossary_terms \
    WHERE scope = ?1 AND source_lang = ?2 AND target_lang = ?3 ORDER BY term";
const UPSERT_TERM: &str = "INSERT OR REPLACE INTO glossary_terms \
    (scope, source_lang, target_lang, term, rendering, translation) VALUES (?1, ?2, ?3, ?4, ?5, ?6)";
const DELETE_TERM: &str = "DELETE FROM glossary_terms \
    WHERE scope = ?1 AND source_lang = ?2 AND target_lang = ?3 AND term = ?4";

pub(crate) fn scope_key(scope: GlossaryScope) -> String {
    match scope {
        GlossaryScope::Global => GLOBAL_SCOPE.to_owned(),
        GlossaryScope::Document(id) => id.0.to_string(),
    }
}

fn rendering_columns(rendering: &Rendering) -> (&'static str, Option<&str>) {
    match rendering {
        Rendering::Translate(target) => (RENDERING_TRANSLATE, Some(target.as_str())),
        Rendering::KeepOriginal => (RENDERING_KEEP_ORIGINAL, None),
    }
}

fn parse_rendering(kind: &str, translation: Option<String>) -> Result<Rendering, StoreError> {
    match (kind, translation) {
        (RENDERING_TRANSLATE, Some(target)) => Ok(Rendering::Translate(target)),
        (RENDERING_KEEP_ORIGINAL, None) => Ok(Rendering::KeepOriginal),
        _ => Err(StoreError::Corrupt),
    }
}

struct TermRow {
    term: String,
    rendering: String,
    translation: Option<String>,
}

impl TermRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            term: row.get(0)?,
            rendering: row.get(1)?,
            translation: row.get(2)?,
        })
    }

    fn into_term(self) -> Result<GlossaryTerm, StoreError> {
        let rendering = parse_rendering(&self.rendering, self.translation)?;
        GlossaryTerm::new(&self.term, rendering).map_err(|_| StoreError::Corrupt)
    }
}

impl GlossaryRepo for SqliteStore {
    fn terms(
        &self,
        scope: GlossaryScope,
        pair: &LanguagePair,
    ) -> Result<Vec<GlossaryTerm>, StoreError> {
        self.with_connection(|connection| {
            let mut statement = connection.prepare_cached(SELECT_TERMS)?;
            let rows = statement
                .query_map(
                    params![scope_key(scope), pair.source.as_str(), pair.target.as_str()],
                    TermRow::read,
                )?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(rows
                .into_iter()
                .map(TermRow::into_term)
                .collect::<Result<Vec<_>, _>>()?)
        })
    }

    fn save_term(
        &self,
        scope: GlossaryScope,
        pair: &LanguagePair,
        term: &GlossaryTerm,
    ) -> Result<(), StoreError> {
        self.with_connection(|connection| {
            if let GlossaryScope::Document(id) = scope {
                ensure_document(connection, id)?;
            }
            let (rendering, translation) = rendering_columns(term.rendering());
            connection.prepare_cached(UPSERT_TERM)?.execute(params![
                scope_key(scope),
                pair.source.as_str(),
                pair.target.as_str(),
                term.source(),
                rendering,
                translation,
            ])?;
            Ok(())
        })
    }

    fn delete_term(
        &self,
        scope: GlossaryScope,
        pair: &LanguagePair,
        source: &str,
    ) -> Result<(), StoreError> {
        self.with_connection(|connection| {
            connection.prepare_cached(DELETE_TERM)?.execute(params![
                scope_key(scope),
                pair.source.as_str(),
                pair.target.as_str(),
                source,
            ])?;
            Ok(())
        })
    }
}
