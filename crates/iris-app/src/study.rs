use iris_domain::document::SkipPolicy;
use iris_domain::engine::{EngineId, next_fallback};
use iris_domain::events::{DomainEvent, FailureReason};
use iris_domain::glossary::{Glossary, GlossaryTerm, Rendering};
use iris_domain::language::LanguagePair;
use iris_domain::library::{Block, BlockId, DocumentId, DocumentRecord};
use iris_domain::ports::{GlossaryScope, RequestKind, StoreError, TranslateRequest};
use iris_domain::queue::Priority;
use iris_domain::translation::Display;
use thiserror::Error;

use crate::queue::QueuedJob;
use crate::{
    AppError, AttemptError, BlockState, BlockView, Inner, Iris, attempt_block, failure_reason,
    find_with_previous,
};

#[derive(Debug, Error, PartialEq, Eq)]
pub enum StudyError {
    #[error(transparent)]
    App(#[from] AppError),
    #[error("glossary term is blank")]
    BlankTerm,
    #[error("retranslation failed")]
    Retranslation(FailureReason),
}

impl From<StoreError> for StudyError {
    fn from(error: StoreError) -> Self {
        Self::App(AppError::Store(error))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TermScope {
    Global,
    Document,
}

impl TermScope {
    fn within(self, document_id: DocumentId) -> GlossaryScope {
        match self {
            Self::Global => GlossaryScope::Global,
            Self::Document => GlossaryScope::Document(document_id),
        }
    }

    fn owner(self, document_id: DocumentId) -> Option<DocumentId> {
        match self {
            Self::Global => None,
            Self::Document => Some(document_id),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlossaryEntry {
    pub term: GlossaryTerm,
    pub scope: TermScope,
    pub paragraphs: u32,
    pub overridden: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentGlossary {
    pub pair: LanguagePair,
    pub entries: Vec<GlossaryEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermRef {
    pub scope: TermScope,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermDraft {
    pub scope: TermScope,
    pub source: String,
    pub rendering: Rendering,
    pub replacing: Option<TermRef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlossaryChange {
    pub requeued: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Retranslation {
    pub text: String,
    pub engine: EngineId,
}

struct ScopedTerms {
    global: Vec<GlossaryTerm>,
    own: Vec<GlossaryTerm>,
}

impl ScopedTerms {
    fn owns(&self, term: &GlossaryTerm) -> bool {
        self.own
            .iter()
            .any(|own| same_source(own.source(), term.source()))
    }
}

impl Iris {
    pub async fn glossary(&self, document_id: DocumentId) -> Result<DocumentGlossary, StudyError> {
        let inner = &self.inner;
        let document = inner.services.documents.document(document_id)?;
        let pair = inner.pair(&document);
        let terms = inner.scoped_terms(document_id, &pair)?;
        let blocks = inner.extracted_blocks(&document)?;
        let global = terms.global.iter().map(|term| GlossaryEntry {
            term: term.clone(),
            scope: TermScope::Global,
            paragraphs: occurrences(term, &blocks, inner.skip_policy()),
            overridden: terms.owns(term),
        });
        let own = terms.own.iter().map(|term| GlossaryEntry {
            term: term.clone(),
            scope: TermScope::Document,
            paragraphs: occurrences(term, &blocks, inner.skip_policy()),
            overridden: false,
        });
        Ok(DocumentGlossary {
            pair,
            entries: sorted(global.chain(own).collect()),
        })
    }

    pub async fn page_glossary(
        &self,
        document_id: DocumentId,
        section: u32,
    ) -> Result<Vec<GlossaryEntry>, StudyError> {
        let inner = &self.inner;
        let document = inner.services.documents.document(document_id)?;
        let pair = inner.pair(&document);
        let terms = inner.scoped_terms(document_id, &pair)?;
        let blocks = inner.ensure_section(&document, section).await?;
        let effective = Glossary::effective(
            &Glossary::new(pair.clone(), terms.global.clone()),
            &Glossary::new(pair, terms.own.clone()),
        );
        let entries = effective
            .terms()
            .iter()
            .map(|term| GlossaryEntry {
                term: term.clone(),
                scope: if terms.owns(term) {
                    TermScope::Document
                } else {
                    TermScope::Global
                },
                paragraphs: occurrences(term, &blocks, inner.skip_policy()),
                overridden: false,
            })
            .filter(|entry| entry.paragraphs > 0)
            .collect();
        Ok(sorted(entries))
    }

    pub async fn save_glossary_term(
        &self,
        document_id: DocumentId,
        draft: TermDraft,
    ) -> Result<GlossaryChange, StudyError> {
        let inner = &self.inner;
        let term = term_of(&draft)?;
        let document = inner.services.documents.document(document_id)?;
        let pair = inner.pair(&document);
        let repo = &inner.services.glossary;
        if let Some(previous) = draft.replacing {
            repo.delete_term(previous.scope.within(document_id), &pair, &previous.source)?;
        }
        repo.save_term(draft.scope.within(document_id), &pair, &term)?;
        inner.requeue_stale(draft.scope.owner(document_id)).await
    }

    pub async fn global_glossary(&self) -> Result<DocumentGlossary, StudyError> {
        let inner = &self.inner;
        let pair = inner.default_pair();
        let terms = inner
            .services
            .glossary
            .terms(GlossaryScope::Global, &pair)?;
        let blocks = inner.library_blocks(&pair)?;
        let entries = terms
            .iter()
            .map(|term| GlossaryEntry {
                term: term.clone(),
                scope: TermScope::Global,
                paragraphs: occurrences(term, &blocks, inner.skip_policy()),
                overridden: false,
            })
            .collect();
        Ok(DocumentGlossary {
            pair,
            entries: sorted(entries),
        })
    }

    pub async fn save_global_glossary_term(
        &self,
        draft: TermDraft,
    ) -> Result<GlossaryChange, StudyError> {
        let inner = &self.inner;
        let term = term_of(&draft)?;
        let pair = inner.default_pair();
        let repo = &inner.services.glossary;
        if let Some(previous) = draft.replacing {
            repo.delete_term(GlossaryScope::Global, &pair, &previous.source)?;
        }
        repo.save_term(GlossaryScope::Global, &pair, &term)?;
        inner.requeue_stale(None).await
    }

    pub async fn delete_global_glossary_term(
        &self,
        source: String,
    ) -> Result<GlossaryChange, StudyError> {
        let inner = &self.inner;
        let pair = inner.default_pair();
        inner
            .services
            .glossary
            .delete_term(GlossaryScope::Global, &pair, &source)?;
        inner.requeue_stale(None).await
    }

    pub async fn delete_glossary_term(
        &self,
        document_id: DocumentId,
        term: TermRef,
    ) -> Result<GlossaryChange, StudyError> {
        let inner = &self.inner;
        let document = inner.services.documents.document(document_id)?;
        let pair = inner.pair(&document);
        inner
            .services
            .glossary
            .delete_term(term.scope.within(document_id), &pair, &term.source)?;
        inner.requeue_stale(term.scope.owner(document_id)).await
    }

    pub async fn retranslate_with_instruction(
        &self,
        document_id: DocumentId,
        section: u32,
        block_id: BlockId,
        instruction: String,
    ) -> Result<Retranslation, StudyError> {
        let inner = &self.inner;
        let document = inner.services.documents.document(document_id)?;
        let blocks = inner.ensure_section(&document, section).await?;
        let (block, previous) = find_with_previous(&blocks, block_id, inner.skip_policy())?;
        if !inner.translatable(&block) {
            return Err(AppError::BlockNotFound.into());
        }
        let pair = inner.pair(&document);
        let applied = inner.applied_glossary(&document, &pair, &block.text)?;
        let instruction = instruction.trim();
        let request = TranslateRequest {
            text: block.text.clone(),
            pair,
            context: inner
                .context_before(&document, &block, previous.as_ref())
                .await,
            glossary: applied.terms().to_vec(),
            kind: RequestKind::Paragraph,
            instruction: (!instruction.is_empty()).then(|| instruction.to_owned()),
        };
        let request = inner.table_request(&document, &block, request).await;
        inner.propose(&request, &block).await
    }

    pub async fn revert_edit(
        &self,
        document_id: DocumentId,
        section: u32,
        block_id: BlockId,
    ) -> Result<BlockView, StudyError> {
        let inner = &self.inner;
        let document = inner.services.documents.document(document_id)?;
        let blocks = inner.ensure_section(&document, section).await?;
        let (block, previous) = find_with_previous(&blocks, block_id, inner.skip_policy())?;
        inner.services.translations.delete_user_edit(
            document_id,
            &block.text_hash,
            &document.target_lang,
        )?;
        let shown = inner.display_for(&document, &block).await?;
        let state = if !inner.translatable(&block) {
            BlockState::Untranslatable
        } else if matches!(shown.display, Display::Translated { .. }) {
            BlockState::Done
        } else {
            inner.requeue(document_id, &block, previous);
            inner.wake.notify_one();
            BlockState::Queued
        };
        Ok(BlockView {
            block,
            display: shown.display,
            provenance: shown.provenance,
            state,
            edited_at: shown.edited_at,
        })
    }
}

impl Inner {
    fn scoped_terms(
        &self,
        document_id: DocumentId,
        pair: &LanguagePair,
    ) -> Result<ScopedTerms, StoreError> {
        let repo = &self.services.glossary;
        Ok(ScopedTerms {
            global: repo.terms(GlossaryScope::Global, pair)?,
            own: repo.terms(GlossaryScope::Document(document_id), pair)?,
        })
    }

    fn extracted_blocks(&self, document: &DocumentRecord) -> Result<Vec<Block>, StoreError> {
        let version = self.services.source.extractor_version();
        let mut blocks = Vec::new();
        for section in 0..document.section_count {
            if let Some(found) =
                self.services
                    .documents
                    .section_blocks(document.id, section, version)?
            {
                blocks.extend(found);
            }
        }
        Ok(blocks)
    }

    async fn propose(
        &self,
        request: &TranslateRequest,
        block: &Block,
    ) -> Result<Retranslation, StudyError> {
        let engines = self.engines.read().await.clone();
        let mut engine = engines
            .active()
            .ok_or(StudyError::Retranslation(FailureReason::EngineUnavailable))?;
        loop {
            let id = engine.descriptor().id.clone();
            match attempt_block(engine.as_ref(), request, block).await {
                Ok(text) => return Ok(Retranslation { text, engine: id }),
                Err(AttemptError::Implausible) => {
                    return Err(StudyError::Retranslation(FailureReason::InvalidOutput));
                }
                Err(AttemptError::Engine(error)) => {
                    engine = next_fallback(&id, &engines.descriptors())
                        .and_then(|next| engines.get(&next))
                        .ok_or_else(|| StudyError::Retranslation(failure_reason(&error)))?;
                }
            }
        }
    }

    fn requeue(&self, document_id: DocumentId, block: &Block, previous: Option<Block>) {
        self.lock_queue().enqueue(QueuedJob {
            document_id,
            block: block.clone(),
            previous,
            priority: Priority::Visible,
            engine: None,
        });
        self.services.events.emit(DomainEvent::BlockQueued {
            document_id,
            block_id: block.id,
        });
    }

    fn default_pair(&self) -> LanguagePair {
        LanguagePair::new(
            self.settings.fallback_source.clone(),
            self.lock_default_target().clone(),
        )
    }

    fn library_blocks(&self, pair: &LanguagePair) -> Result<Vec<Block>, StoreError> {
        let mut blocks = Vec::new();
        for document in self.services.documents.documents()? {
            if &self.pair(&document) == pair {
                blocks.extend(self.extracted_blocks(&document)?);
            }
        }
        Ok(blocks)
    }

    async fn requeue_stale(&self, owner: Option<DocumentId>) -> Result<GlossaryChange, StudyError> {
        let Some((visible_document, section)) = self.lock_queue().visible() else {
            return Ok(GlossaryChange { requeued: 0 });
        };
        if owner.is_some_and(|owner| owner != visible_document) {
            return Ok(GlossaryChange { requeued: 0 });
        }
        let document = self.services.documents.document(visible_document)?;
        let blocks = self.ensure_section(&document, section).await?;
        let mut requeued: u32 = 0;
        let mut previous: Option<Block> = None;
        let policy = self.skip_policy();
        for block in blocks.iter().filter(|block| block.is_translatable(policy)) {
            let shown = self.display_for(&document, block).await?;
            if matches!(shown.display, Display::Stale { .. }) {
                self.requeue(visible_document, block, previous.clone());
                requeued += 1;
            }
            previous = Some(block.clone());
        }
        if requeued > 0 {
            self.wake.notify_one();
        }
        Ok(GlossaryChange { requeued })
    }
}

fn term_of(draft: &TermDraft) -> Result<GlossaryTerm, StudyError> {
    let rendering = match &draft.rendering {
        Rendering::Translate(target) if target.trim().is_empty() => {
            return Err(StudyError::BlankTerm);
        }
        Rendering::Translate(target) => Rendering::Translate(target.trim().to_owned()),
        Rendering::KeepOriginal => Rendering::KeepOriginal,
    };
    GlossaryTerm::new(&draft.source, rendering).map_err(|_| StudyError::BlankTerm)
}

fn same_source(left: &str, right: &str) -> bool {
    left.to_lowercase() == right.to_lowercase()
}

fn occurrences(term: &GlossaryTerm, blocks: &[Block], policy: SkipPolicy) -> u32 {
    let found = blocks
        .iter()
        .filter(|block| block.is_translatable(policy) && term.occurs_in(&block.text))
        .count();
    u32::try_from(found).unwrap_or(u32::MAX)
}

fn sorted(mut entries: Vec<GlossaryEntry>) -> Vec<GlossaryEntry> {
    entries.sort_by_key(|entry| (entry.term.source().to_lowercase(), entry.scope));
    entries
}
