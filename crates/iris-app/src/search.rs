use std::collections::HashMap;

use iris_domain::library::{Block, BlockId, DocumentId, DocumentRecord};
use iris_domain::search::{
    CANDIDATE_FACTOR, MAX_SEARCH_HITS, MatchSide, SNIPPET_CONTEXT_CHARS, SearchCoverage,
    SearchQuery, SearchScope, Snippet, snippet,
};
use iris_domain::translation::Display;

use crate::{AppError, Iris};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub document: DocumentRecord,
    pub section: u32,
    pub block_id: BlockId,
    pub side: MatchSide,
    pub snippet: Snippet,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchResults {
    pub hits: Vec<SearchHit>,
    pub coverage: SearchCoverage,
}

impl Iris {
    pub async fn search(&self, scope: SearchScope, raw: &str) -> Result<SearchResults, AppError> {
        let inner = &self.inner;
        let version = inner.services.source.extractor_version();
        if let SearchScope::Document(document_id) = scope {
            inner.services.documents.document(document_id)?;
        }
        let coverage = inner.services.search.coverage(scope, version)?;
        let Some(query) = SearchQuery::parse(raw) else {
            return Ok(SearchResults {
                hits: Vec::new(),
                coverage,
            });
        };
        let candidates = inner.services.search.candidates(
            scope,
            &query,
            MAX_SEARCH_HITS.saturating_mul(CANDIDATE_FACTOR),
        )?;
        let mut documents: HashMap<DocumentId, DocumentRecord> = HashMap::new();
        let mut sections: HashMap<(DocumentId, u32), Option<Vec<Block>>> = HashMap::new();
        let mut hits = Vec::new();
        for candidate in candidates {
            if hits.len() >= MAX_SEARCH_HITS as usize {
                break;
            }
            let document = match documents.get(&candidate.document_id) {
                Some(document) => document.clone(),
                None => {
                    let document = inner.services.documents.document(candidate.document_id)?;
                    documents.insert(candidate.document_id, document.clone());
                    document
                }
            };
            let key = (candidate.document_id, candidate.section);
            if let std::collections::hash_map::Entry::Vacant(slot) = sections.entry(key) {
                slot.insert(inner.services.documents.section_blocks(
                    candidate.document_id,
                    candidate.section,
                    version,
                )?);
            }
            let Some(block) = sections
                .get(&key)
                .and_then(Option::as_ref)
                .and_then(|blocks| blocks.iter().find(|block| block.id == candidate.block_id))
                .cloned()
            else {
                continue;
            };
            let text = match candidate.side {
                MatchSide::Original => Some(block.text.clone()),
                MatchSide::Translation if inner.translatable(&block) => {
                    match inner.display_for(&document, &block).await?.display {
                        Display::Translated { text, .. }
                        | Display::UserEdit { text }
                        | Display::Stale { text, .. } => Some(text),
                        Display::Source => None,
                    }
                }
                MatchSide::Translation => None,
            };
            if let Some(found) = text
                .as_deref()
                .and_then(|text| snippet(text, &query, SNIPPET_CONTEXT_CHARS))
            {
                hits.push(SearchHit {
                    document,
                    section: candidate.section,
                    block_id: candidate.block_id,
                    side: candidate.side,
                    snippet: found,
                });
            }
        }
        Ok(SearchResults { hits, coverage })
    }
}
