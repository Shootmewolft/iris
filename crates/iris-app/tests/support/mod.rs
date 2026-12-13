#![allow(dead_code)]

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use iris_app::{Iris, ReaderSettings, Services};
use iris_domain::document::{BlockKind, ContentHasher, Rect, TextHash};
use iris_domain::engine::{EngineDescriptor, EngineId, EngineKind, Tier};
use iris_domain::events::DomainEvent;
use iris_domain::glossary::GlossaryTerm;
use iris_domain::language::{LanguageCode, LanguagePair};
use iris_domain::library::{
    Block, BlockId, DocumentFormat, DocumentId, DocumentInfo, DocumentPassword, DocumentRecord,
    ExtractedBlock, NewDocument, RenderedPage, SectionKind,
};
use iris_domain::ports::{
    Clock, DocumentRepo, DocumentSource, EngineError, EventSink, GlossaryRepo, GlossaryScope,
    PageRenderer, SourceError, StoreError, TranslateRequest, TranslationEngine, TranslationRepo,
};
use iris_domain::translation::{PromptVersion, StoredTranslation, Timestamp, UserEdit};
use tokio::sync::{Semaphore, mpsc};

const RECOVERY_INTERVAL: Duration = Duration::from_millis(10);
pub const EVENT_TIMEOUT: Duration = Duration::from_secs(5);
pub const QUIET_PERIOD: Duration = Duration::from_millis(300);
pub const NOW: i64 = 1_000;

pub fn lang(code: &str) -> LanguageCode {
    LanguageCode::parse(code).unwrap()
}

pub fn en_es() -> LanguagePair {
    LanguagePair::new(lang("en"), lang("es"))
}

pub fn paragraph(text: &str) -> ExtractedBlock {
    ExtractedBlock {
        kind: BlockKind::Paragraph,
        text: text.to_owned(),
        rect: None,
        ocr_confidence: None,
    }
}

pub fn heading(text: &str) -> ExtractedBlock {
    ExtractedBlock {
        kind: BlockKind::Heading,
        text: text.to_owned(),
        rect: None,
        ocr_confidence: None,
    }
}

pub fn caption(text: &str) -> ExtractedBlock {
    ExtractedBlock {
        kind: BlockKind::Caption,
        text: text.to_owned(),
        rect: None,
        ocr_confidence: None,
    }
}

pub fn table(grid: &iris_domain::table::TableGrid) -> ExtractedBlock {
    ExtractedBlock {
        kind: BlockKind::Table,
        text: grid.to_json(),
        rect: None,
        ocr_confidence: None,
    }
}

pub fn figure(rect: Option<Rect>) -> ExtractedBlock {
    ExtractedBlock {
        kind: BlockKind::Figure,
        text: String::new(),
        rect,
        ocr_confidence: None,
    }
}

pub fn code(text: &str) -> ExtractedBlock {
    ExtractedBlock {
        kind: BlockKind::Code,
        text: text.to_owned(),
        rect: None,
        ocr_confidence: None,
    }
}

pub struct FakeSource {
    pages: Vec<Vec<ExtractedBlock>>,
    password: Option<DocumentPassword>,
    pub extractions: AtomicUsize,
    regions: bool,
    damaged: Mutex<Option<u32>>,
    version: AtomicU32,
}

const FIRST_EXTRACTOR_VERSION: u32 = 1;

impl FakeSource {
    pub fn new(pages: Vec<Vec<ExtractedBlock>>) -> Self {
        Self {
            pages,
            password: None,
            extractions: AtomicUsize::new(0),
            regions: false,
            damaged: Mutex::new(None),
            version: AtomicU32::new(FIRST_EXTRACTOR_VERSION),
        }
    }

    pub fn damaging(self, section: u32) -> Self {
        *self.damaged.lock().unwrap() = Some(section);
        self
    }

    pub fn upgrade_extractor(&self) {
        self.version.fetch_add(1, Ordering::SeqCst);
    }

    pub fn repair(&self) {
        *self.damaged.lock().unwrap() = None;
    }

    pub fn rendering_regions(mut self) -> Self {
        self.regions = true;
        self
    }

    pub fn locked(pages: Vec<Vec<ExtractedBlock>>, password: &str) -> Self {
        Self {
            password: Some(DocumentPassword::new(password.to_owned())),
            ..Self::new(pages)
        }
    }

    fn check(&self, given: Option<&DocumentPassword>) -> Result<(), SourceError> {
        match (&self.password, given) {
            (None, _) => Ok(()),
            (Some(_), None) => Err(SourceError::Encrypted),
            (Some(expected), Some(given)) if expected == given => Ok(()),
            (Some(_), Some(_)) => Err(SourceError::WrongPassword),
        }
    }
}

impl DocumentSource for FakeSource {
    fn extractor_version(&self) -> u32 {
        self.version.load(Ordering::SeqCst)
    }

    fn is_scanned_section(
        &self,
        _path: &Path,
        section: u32,
        _password: Option<&DocumentPassword>,
    ) -> bool {
        self.pages
            .get(section as usize)
            .is_some_and(|page| iris_domain::ocr::is_scanned_page(page, FAKE_PAGE_SIZE))
    }

    fn probe(
        &self,
        path: &Path,
        password: Option<&DocumentPassword>,
    ) -> Result<DocumentInfo, SourceError> {
        self.check(password)?;
        let mut hasher = ContentHasher::new();
        hasher.update(path.to_string_lossy().as_bytes());
        Ok(DocumentInfo {
            content_hash: hasher.finish(),
            format: DocumentFormat::Pdf,
            title: Some("Fake book".to_owned()),
            section_kind: SectionKind::Page,
            section_count: u32::try_from(self.pages.len()).unwrap(),
        })
    }

    fn extract_section(
        &self,
        _path: &Path,
        section: u32,
        password: Option<&DocumentPassword>,
    ) -> Result<Vec<ExtractedBlock>, SourceError> {
        self.check(password)?;
        self.extractions.fetch_add(1, Ordering::SeqCst);
        if *self.damaged.lock().unwrap() == Some(section) {
            return Err(SourceError::Unreadable);
        }
        self.pages
            .get(section as usize)
            .cloned()
            .ok_or(SourceError::SectionOutOfRange)
    }
}

pub const FAKE_PAGE_SIZE: iris_domain::ocr::PageSize = iris_domain::ocr::PageSize {
    width_pt: 612.0,
    height_pt: 792.0,
};

impl PageRenderer for FakeSource {
    fn page_size(
        &self,
        _path: &Path,
        section: u32,
        password: Option<&DocumentPassword>,
    ) -> Result<iris_domain::ocr::PageSize, SourceError> {
        self.check(password)?;
        if section as usize >= self.pages.len() {
            return Err(SourceError::SectionOutOfRange);
        }
        Ok(FAKE_PAGE_SIZE)
    }

    fn render_section(
        &self,
        _path: &Path,
        section: u32,
        width_px: u32,
        password: Option<&DocumentPassword>,
    ) -> Result<RenderedPage, SourceError> {
        self.check(password)?;
        if section as usize >= self.pages.len() {
            return Err(SourceError::SectionOutOfRange);
        }
        Ok(RenderedPage {
            png: format!("page {section}").into_bytes(),
            width_px,
            height_px: width_px * 2,
        })
    }

    fn render_region(
        &self,
        _path: &Path,
        section: u32,
        region: Rect,
        width_px: u32,
        password: Option<&DocumentPassword>,
    ) -> Result<RenderedPage, SourceError> {
        self.check(password)?;
        if !self.regions {
            return Err(SourceError::BackendUnavailable);
        }
        Ok(RenderedPage {
            png: region_png(section, region),
            width_px,
            height_px: width_px / 2,
        })
    }

    fn embedded_image(
        &self,
        _path: &Path,
        section: u32,
        figure: u32,
        width_px: u32,
    ) -> Result<RenderedPage, SourceError> {
        if !self.regions {
            return Err(SourceError::BackendUnavailable);
        }
        Ok(RenderedPage {
            png: embedded_png(section, figure),
            width_px,
            height_px: width_px / 2,
        })
    }
}

pub fn embedded_png(section: u32, figure: u32) -> Vec<u8> {
    format!("embedded {section} {figure}").into_bytes()
}

pub fn region_png(section: u32, region: Rect) -> Vec<u8> {
    format!(
        "region {section} {} {} {} {}",
        region.x, region.y, region.width, region.height
    )
    .into_bytes()
}

#[derive(Default)]
struct StoreState {
    documents: Vec<DocumentRecord>,
    sections: HashMap<(DocumentId, u32), (u32, Vec<Block>)>,
    next_block: i64,
    translations: Vec<StoredTranslation>,
    edits: HashMap<(DocumentId, TextHash, LanguageCode), UserEdit>,
    glossary: Vec<(GlossaryScope, LanguagePair, GlossaryTerm)>,
    notes: Vec<iris_domain::notes::Note>,
    next_note: i64,
    background: Vec<iris_domain::ports::BackgroundRequest>,
    conditions: HashMap<(DocumentId, u32), iris_domain::library::SectionCondition>,
}

#[derive(Default)]
pub struct MemoryStore {
    state: Mutex<StoreState>,
}

impl MemoryStore {
    pub fn translation_count(&self) -> usize {
        self.state.lock().unwrap().translations.len()
    }
}

impl StoreState {
    fn block_hashes(&self, owner: impl Fn(DocumentId) -> bool) -> Vec<TextHash> {
        self.sections
            .iter()
            .filter(|((id, _), _)| owner(*id))
            .flat_map(|(_, (_, blocks))| blocks.iter().map(|block| block.text_hash))
            .collect()
    }
}

impl DocumentRepo for MemoryStore {
    fn delete_document(&self, id: DocumentId) -> Result<(), StoreError> {
        let mut state = self.state.lock().unwrap();
        if !state.documents.iter().any(|d| d.id == id) {
            return Err(StoreError::NotFound);
        }
        let own = state.block_hashes(|owner| owner == id);
        let shared = state.block_hashes(|owner| owner != id);
        state
            .translations
            .retain(|t| !own.contains(&t.key.text_hash) || shared.contains(&t.key.text_hash));
        state.documents.retain(|d| d.id != id);
        state.sections.retain(|(owner, _), _| *owner != id);
        state.edits.retain(|(owner, _, _), _| *owner != id);
        state.notes.retain(|note| note.document_id != id);
        state
            .glossary
            .retain(|(scope, _, _)| *scope != GlossaryScope::Document(id));
        state.background.retain(|request| request.document_id != id);
        state.conditions.retain(|(owner, _), _| *owner != id);
        Ok(())
    }

    fn mark_section(
        &self,
        id: DocumentId,
        section: u32,
        condition: iris_domain::library::SectionCondition,
    ) -> Result<(), StoreError> {
        let mut state = self.state.lock().unwrap();
        if state.sections.contains_key(&(id, section)) {
            state.conditions.insert((id, section), condition);
        }
        Ok(())
    }

    fn section_conditions(
        &self,
        id: DocumentId,
    ) -> Result<Vec<(u32, iris_domain::library::SectionCondition)>, StoreError> {
        let state = self.state.lock().unwrap();
        let mut found: Vec<_> = state
            .conditions
            .iter()
            .filter(|((owner, _), _)| *owner == id)
            .map(|((_, section), condition)| (*section, *condition))
            .collect();
        found.sort_by_key(|(section, _)| *section);
        Ok(found)
    }

    fn forget_section(&self, id: DocumentId, section: u32) -> Result<(), StoreError> {
        let mut state = self.state.lock().unwrap();
        state.sections.remove(&(id, section));
        state.conditions.remove(&(id, section));
        Ok(())
    }

    fn upsert_document(&self, document: &NewDocument) -> Result<DocumentRecord, StoreError> {
        let mut state = self.state.lock().unwrap();
        if let Some(existing) = state
            .documents
            .iter_mut()
            .find(|d| d.content_hash == document.info.content_hash)
        {
            existing.path = document.path.clone();
            existing.opened_at = document.opened_at;
            return Ok(existing.clone());
        }
        let record = DocumentRecord {
            id: DocumentId(i64::try_from(state.documents.len()).unwrap() + 1),
            content_hash: document.info.content_hash,
            format: document.info.format,
            title: document.info.title.clone(),
            path: document.path.clone(),
            section_kind: document.info.section_kind,
            section_count: document.info.section_count,
            source_lang: document.source_lang.clone(),
            target_lang: document.target_lang.clone(),
            last_section: 0,
            opened_at: document.opened_at,
        };
        state.documents.push(record.clone());
        Ok(record)
    }

    fn document(&self, id: DocumentId) -> Result<DocumentRecord, StoreError> {
        let state = self.state.lock().unwrap();
        state
            .documents
            .iter()
            .find(|d| d.id == id)
            .cloned()
            .ok_or(StoreError::NotFound)
    }

    fn documents(&self) -> Result<Vec<DocumentRecord>, StoreError> {
        Ok(self.state.lock().unwrap().documents.clone())
    }

    fn save_position(&self, id: DocumentId, section: u32, at: Timestamp) -> Result<(), StoreError> {
        let mut state = self.state.lock().unwrap();
        let document = state
            .documents
            .iter_mut()
            .find(|d| d.id == id)
            .ok_or(StoreError::NotFound)?;
        document.last_section = section;
        document.opened_at = at;
        Ok(())
    }

    fn set_source_lang(&self, id: DocumentId, lang: &LanguageCode) -> Result<(), StoreError> {
        let mut state = self.state.lock().unwrap();
        let document = state
            .documents
            .iter_mut()
            .find(|d| d.id == id)
            .ok_or(StoreError::NotFound)?;
        document.source_lang = Some(lang.clone());
        Ok(())
    }

    fn section_blocks(
        &self,
        id: DocumentId,
        section: u32,
        extractor_version: u32,
    ) -> Result<Option<Vec<Block>>, StoreError> {
        let state = self.state.lock().unwrap();
        Ok(state
            .sections
            .get(&(id, section))
            .filter(|(version, _)| *version == extractor_version)
            .map(|(_, blocks)| blocks.clone()))
    }

    fn save_section(
        &self,
        id: DocumentId,
        section: u32,
        extractor_version: u32,
        blocks: &[ExtractedBlock],
    ) -> Result<Vec<Block>, StoreError> {
        let mut state = self.state.lock().unwrap();
        state.conditions.remove(&(id, section));
        let mut stored = Vec::new();
        for (order, block) in blocks.iter().enumerate() {
            state.next_block += 1;
            stored.push(Block {
                id: BlockId(state.next_block),
                document_id: id,
                section,
                order: u32::try_from(order).unwrap(),
                kind: block.kind,
                text: block.text.clone(),
                text_hash: TextHash::of(&block.text),
                rect: block.rect,
                ocr_confidence: block.ocr_confidence,
            });
        }
        state
            .sections
            .insert((id, section), (extractor_version, stored.clone()));
        Ok(stored)
    }
}

impl TranslationRepo for MemoryStore {
    fn forget_translations(
        &self,
        document_id: DocumentId,
        target: &LanguageCode,
    ) -> Result<(), StoreError> {
        let mut state = self.state.lock().unwrap();
        let hashes = state.block_hashes(|id| id == document_id);
        state
            .translations
            .retain(|t| &t.key.pair.target != target || !hashes.contains(&t.key.text_hash));
        Ok(())
    }

    fn translations(
        &self,
        text_hash: &TextHash,
        pair: &LanguagePair,
    ) -> Result<Vec<StoredTranslation>, StoreError> {
        let state = self.state.lock().unwrap();
        Ok(state
            .translations
            .iter()
            .filter(|t| &t.key.text_hash == text_hash && &t.key.pair == pair)
            .cloned()
            .collect())
    }

    fn save_translation(&self, translation: &StoredTranslation) -> Result<(), StoreError> {
        let mut state = self.state.lock().unwrap();
        state.translations.retain(|t| t.key != translation.key);
        state.translations.push(translation.clone());
        Ok(())
    }

    fn user_edit(
        &self,
        document_id: DocumentId,
        text_hash: &TextHash,
        target: &LanguageCode,
    ) -> Result<Option<UserEdit>, StoreError> {
        let state = self.state.lock().unwrap();
        Ok(state
            .edits
            .get(&(document_id, *text_hash, target.clone()))
            .cloned())
    }

    fn save_user_edit(
        &self,
        document_id: DocumentId,
        text_hash: &TextHash,
        target: &LanguageCode,
        edit: &UserEdit,
    ) -> Result<(), StoreError> {
        let mut state = self.state.lock().unwrap();
        state
            .edits
            .insert((document_id, *text_hash, target.clone()), edit.clone());
        Ok(())
    }

    fn delete_user_edit(
        &self,
        document_id: DocumentId,
        text_hash: &TextHash,
        target: &LanguageCode,
    ) -> Result<(), StoreError> {
        let mut state = self.state.lock().unwrap();
        state
            .edits
            .remove(&(document_id, *text_hash, target.clone()));
        Ok(())
    }
}

impl GlossaryRepo for MemoryStore {
    fn terms(
        &self,
        scope: GlossaryScope,
        pair: &LanguagePair,
    ) -> Result<Vec<GlossaryTerm>, StoreError> {
        let state = self.state.lock().unwrap();
        Ok(state
            .glossary
            .iter()
            .filter(|(s, p, _)| *s == scope && p == pair)
            .map(|(_, _, term)| term.clone())
            .collect())
    }

    fn save_term(
        &self,
        scope: GlossaryScope,
        pair: &LanguagePair,
        term: &GlossaryTerm,
    ) -> Result<(), StoreError> {
        let mut state = self.state.lock().unwrap();
        state
            .glossary
            .retain(|(s, p, t)| !(*s == scope && p == pair && t.source() == term.source()));
        state.glossary.push((scope, pair.clone(), term.clone()));
        Ok(())
    }

    fn delete_term(
        &self,
        scope: GlossaryScope,
        pair: &LanguagePair,
        source: &str,
    ) -> Result<(), StoreError> {
        let mut state = self.state.lock().unwrap();
        state
            .glossary
            .retain(|(s, p, t)| !(*s == scope && p == pair && t.source() == source));
        Ok(())
    }
}

impl iris_domain::ports::NoteRepo for MemoryStore {
    fn notes(&self, document_id: DocumentId) -> Result<Vec<iris_domain::notes::Note>, StoreError> {
        let state = self.state.lock().unwrap();
        let mut notes: Vec<_> = state
            .notes
            .iter()
            .filter(|note| note.document_id == document_id)
            .cloned()
            .collect();
        notes.sort_by_key(|note| (note.block, note.id));
        Ok(notes)
    }

    fn save_note(
        &self,
        note: &iris_domain::notes::NewNote,
    ) -> Result<iris_domain::notes::Note, StoreError> {
        let mut state = self.state.lock().unwrap();
        if !state.documents.iter().any(|d| d.id == note.document_id) {
            return Err(StoreError::NotFound);
        }
        state.next_note += 1;
        let saved = iris_domain::notes::Note {
            id: iris_domain::notes::NoteId(state.next_note),
            document_id: note.document_id,
            block: note.block,
            target: note.target.clone(),
            text: note.text.clone(),
            created_at: note.created_at,
            updated_at: note.created_at,
        };
        state.notes.push(saved.clone());
        Ok(saved)
    }

    fn update_note(
        &self,
        id: iris_domain::notes::NoteId,
        text: &str,
        color: Option<iris_domain::notes::HighlightColor>,
        at: Timestamp,
    ) -> Result<iris_domain::notes::Note, StoreError> {
        let mut state = self.state.lock().unwrap();
        let note = state
            .notes
            .iter_mut()
            .find(|note| note.id == id)
            .ok_or(StoreError::NotFound)?;
        note.text = text.to_owned();
        note.updated_at = at;
        if let (iris_domain::notes::NoteTarget::Passage { color: current, .. }, Some(color)) =
            (&mut note.target, color)
        {
            *current = color;
        }
        Ok(note.clone())
    }

    fn delete_note(&self, id: iris_domain::notes::NoteId) -> Result<(), StoreError> {
        let mut state = self.state.lock().unwrap();
        let before = state.notes.len();
        state.notes.retain(|note| note.id != id);
        if state.notes.len() == before {
            return Err(StoreError::NotFound);
        }
        Ok(())
    }
}

impl iris_domain::ports::SearchIndex for MemoryStore {
    fn candidates(
        &self,
        scope: iris_domain::search::SearchScope,
        query: &iris_domain::search::SearchQuery,
        limit: u32,
    ) -> Result<Vec<iris_domain::search::SearchCandidate>, StoreError> {
        use iris_domain::search::{MatchSide, SearchCandidate, is_searchable};
        let state = self.state.lock().unwrap();
        let mut keys: Vec<_> = state.sections.keys().copied().collect();
        keys.sort();
        let mut found = Vec::new();
        for key in keys {
            if scope.document().is_some_and(|id| id != key.0) {
                continue;
            }
            let document = state.documents.iter().find(|d| d.id == key.0).unwrap();
            for block in &state.sections[&key].1 {
                if is_searchable(block.kind, &block.text) && query.matches(&block.text) {
                    found.push(SearchCandidate {
                        document_id: key.0,
                        section: key.1,
                        block_id: block.id,
                        side: MatchSide::Original,
                    });
                }
                let translated = state.translations.iter().any(|t| {
                    t.key.text_hash == block.text_hash
                        && Some(&t.key.pair.source) == document.source_lang.as_ref()
                        && t.key.pair.target == document.target_lang
                        && query.matches(&t.text)
                });
                let edited = state
                    .edits
                    .get(&(key.0, block.text_hash, document.target_lang.clone()))
                    .is_some_and(|edit| query.matches(&edit.text));
                if block.kind != BlockKind::Table && (translated || edited) {
                    found.push(SearchCandidate {
                        document_id: key.0,
                        section: key.1,
                        block_id: block.id,
                        side: MatchSide::Translation,
                    });
                }
            }
        }
        found.truncate(limit as usize);
        Ok(found)
    }

    fn coverage(
        &self,
        scope: iris_domain::search::SearchScope,
        extractor_version: u32,
    ) -> Result<iris_domain::search::SearchCoverage, StoreError> {
        let state = self.state.lock().unwrap();
        let in_scope = |id: DocumentId| scope.document().is_none_or(|wanted| wanted == id);
        let indexed = state
            .sections
            .iter()
            .filter(|((id, _), (version, _))| in_scope(*id) && *version == extractor_version)
            .count();
        let total: u32 = state
            .documents
            .iter()
            .filter(|d| in_scope(d.id))
            .map(|d| d.section_count)
            .sum();
        Ok(iris_domain::search::SearchCoverage {
            indexed_sections: u32::try_from(indexed).unwrap(),
            total_sections: total,
        })
    }
}

impl iris_domain::ports::BackgroundRepo for MemoryStore {
    fn background_requests(
        &self,
    ) -> Result<Vec<iris_domain::ports::BackgroundRequest>, StoreError> {
        Ok(self.state.lock().unwrap().background.clone())
    }

    fn save_background_request(
        &self,
        request: &iris_domain::ports::BackgroundRequest,
    ) -> Result<(), StoreError> {
        let mut state = self.state.lock().unwrap();
        state
            .background
            .retain(|known| known.document_id != request.document_id);
        state.background.push(*request);
        Ok(())
    }
}

type Responder = dyn Fn(&TranslateRequest) -> Result<String, EngineError> + Send + Sync;

pub struct ScriptedEngine {
    descriptor: EngineDescriptor,
    respond: Box<Responder>,
    pub requests: Mutex<Vec<TranslateRequest>>,
    gate: Option<Arc<Semaphore>>,
    online: Option<Arc<AtomicBool>>,
}

impl ScriptedEngine {
    pub fn new(
        id: &str,
        kind: EngineKind,
        tier: Option<Tier>,
        respond: impl Fn(&TranslateRequest) -> Result<String, EngineError> + Send + Sync + 'static,
    ) -> Self {
        Self {
            descriptor: EngineDescriptor::new(EngineId::new(id).unwrap(), kind, tier),
            respond: Box::new(respond),
            requests: Mutex::new(Vec::new()),
            gate: None,
            online: None,
        }
    }

    pub fn gated(mut self, gate: Arc<Semaphore>) -> Self {
        self.gate = Some(gate);
        self
    }

    pub fn reachable_while(mut self, online: Arc<AtomicBool>) -> Self {
        self.online = Some(online);
        self
    }

    pub fn request_texts(&self) -> Vec<String> {
        self.requests
            .lock()
            .unwrap()
            .iter()
            .map(|r| r.text.clone())
            .collect()
    }
}

#[async_trait]
impl TranslationEngine for ScriptedEngine {
    fn descriptor(&self) -> &EngineDescriptor {
        &self.descriptor
    }

    fn prompt_version(&self) -> PromptVersion {
        PromptVersion(1)
    }

    async fn is_available(&self) -> bool {
        self.online
            .as_ref()
            .is_none_or(|online| online.load(Ordering::SeqCst))
    }

    async fn translate(&self, request: &TranslateRequest) -> Result<String, EngineError> {
        self.requests.lock().unwrap().push(request.clone());
        if let Some(gate) = &self.gate {
            gate.acquire().await.unwrap().forget();
        }
        (self.respond)(request)
    }
}

pub fn spanish_of(text: &str) -> String {
    let first_word = text.split_whitespace().next().unwrap_or_default();
    format!(
        "Versión en español de «{first_word}»: un párrafo que explica cómo se guardan los datos en el disco y cómo se recuperan después de un fallo."
    )
}

pub fn spanish(request: &TranslateRequest) -> Result<String, EngineError> {
    Ok(spanish_of(&request.text))
}

pub struct RecordingSink {
    sender: mpsc::UnboundedSender<DomainEvent>,
}

impl EventSink for RecordingSink {
    fn emit(&self, event: DomainEvent) {
        let _ = self.sender.send(event);
    }
}

pub struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> Timestamp {
        Timestamp(NOW)
    }
}

pub struct Harness {
    pub iris: Iris,
    pub store: Arc<MemoryStore>,
    pub source: Arc<FakeSource>,
    pub events: mpsc::UnboundedReceiver<DomainEvent>,
}

impl Harness {
    pub fn new(pages: Vec<Vec<ExtractedBlock>>, look_ahead: u32) -> Self {
        Self::with_source(Arc::new(FakeSource::new(pages)), look_ahead)
    }

    pub fn locked(pages: Vec<Vec<ExtractedBlock>>, password: &str) -> Self {
        Self::with_source(Arc::new(FakeSource::locked(pages, password)), 0)
    }

    pub fn restart(self) -> Self {
        let source = self.source.clone();
        let store = self.store.clone();
        drop(self);
        Self::build(source, store, 0)
    }

    pub fn with_regions(pages: Vec<Vec<ExtractedBlock>>, look_ahead: u32) -> Self {
        Self::with_source(
            Arc::new(FakeSource::new(pages).rendering_regions()),
            look_ahead,
        )
    }

    pub fn with_damaged_page(pages: Vec<Vec<ExtractedBlock>>, section: u32) -> Self {
        Self::with_source(
            Arc::new(FakeSource::new(pages).rendering_regions().damaging(section)),
            0,
        )
    }

    fn with_source(source: Arc<FakeSource>, look_ahead: u32) -> Self {
        Self::build(source, Arc::new(MemoryStore::default()), look_ahead)
    }

    fn build(source: Arc<FakeSource>, store: Arc<MemoryStore>, look_ahead: u32) -> Self {
        let (sender, events) = mpsc::unbounded_channel();
        let services = Services {
            source: source.clone(),
            renderer: source.clone(),
            documents: store.clone(),
            translations: store.clone(),
            glossary: store.clone(),
            events: Arc::new(RecordingSink { sender }),
            clock: Arc::new(FixedClock),
            notes: store.clone(),
            search: store.clone(),
            background: store.clone(),
        };
        let settings = ReaderSettings {
            recovery_interval: RECOVERY_INTERVAL,
            look_ahead,
            default_target: lang("es"),
            fallback_source: lang("en"),
        };
        Self {
            iris: Iris::start(services, settings),
            store,
            source,
            events,
        }
    }

    pub async fn next_event(&mut self, accept: impl Fn(&DomainEvent) -> bool) -> DomainEvent {
        tokio::time::timeout(EVENT_TIMEOUT, async {
            loop {
                let event = self.events.recv().await.unwrap();
                if accept(&event) {
                    return event;
                }
            }
        })
        .await
        .unwrap()
    }

    pub async fn drain(&mut self) -> Vec<DomainEvent> {
        let mut seen = Vec::new();
        while let Ok(Some(event)) = tokio::time::timeout(QUIET_PERIOD, self.events.recv()).await {
            seen.push(event);
        }
        seen
    }

    pub fn path() -> PathBuf {
        PathBuf::from("/books/fake.pdf")
    }
}
