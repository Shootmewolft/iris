use std::path::Path;

use iris_domain::document::{ContentHash, ContentHasher};
use iris_domain::library::RenderedPage;
use iris_domain::library::{
    DocumentFormat, DocumentInfo, DocumentPassword, ExtractedBlock, SectionKind,
};
use iris_domain::ports::{DocumentSource, PageRenderer, SourceError};

use crate::docx::read_docx;
use crate::epub::open_book;
use crate::error::FormatError;
use crate::html::read_html;
use crate::kind::FormatKind;
use crate::markdown::read_markdown;
use crate::odt::read_odt;
use crate::plain::read_plain;
use crate::sections::flow_sections;
use crate::segment::Segment;

pub const EXTRACTOR_VERSION: u32 = 1;

#[derive(Debug, Default, Clone, Copy)]
pub struct FormatSource;

impl FormatSource {
    pub fn new() -> Self {
        Self
    }
}

pub(crate) fn load(path: &Path) -> Result<(FormatKind, Vec<u8>), FormatError> {
    let kind = FormatKind::from_path(path).ok_or(FormatError::Unsupported)?;
    Ok((kind, std::fs::read(path)?))
}

struct FlowDocument {
    title: Option<String>,
    segments: Vec<Segment>,
}

fn flow_document(kind: FormatKind, bytes: Vec<u8>) -> Result<FlowDocument, FormatError> {
    let (title, segments) = match kind {
        FormatKind::Docx => {
            let document = read_docx(bytes)?;
            (document.title, document.segments)
        }
        FormatKind::Odt => {
            let document = read_odt(bytes)?;
            (document.title, document.segments)
        }
        FormatKind::Markdown => {
            let document = read_markdown(&bytes);
            (document.title, document.segments)
        }
        FormatKind::Html => {
            let page = read_html(&bytes);
            (page.title, page.segments)
        }
        FormatKind::Text => (None, read_plain(&bytes)),
        FormatKind::Epub => return Err(FormatError::Unsupported),
    };
    Ok(FlowDocument { title, segments })
}

fn content_hash(bytes: &[u8]) -> ContentHash {
    let mut hasher = ContentHasher::new();
    hasher.update(bytes);
    hasher.finish()
}

fn section_index(section: u32) -> Result<usize, FormatError> {
    usize::try_from(section).map_err(|_| FormatError::SectionOutOfRange)
}

fn document_format(kind: FormatKind) -> DocumentFormat {
    match kind {
        FormatKind::Docx => DocumentFormat::Docx,
        FormatKind::Epub => DocumentFormat::Epub,
        FormatKind::Odt => DocumentFormat::Odt,
        FormatKind::Markdown => DocumentFormat::Markdown,
        FormatKind::Text => DocumentFormat::Text,
        FormatKind::Html => DocumentFormat::Html,
    }
}

fn section_kind(kind: FormatKind) -> SectionKind {
    match kind {
        FormatKind::Epub => SectionKind::Chapter,
        _ => SectionKind::Part,
    }
}

impl DocumentSource for FormatSource {
    fn extractor_version(&self) -> u32 {
        EXTRACTOR_VERSION
    }

    fn probe(
        &self,
        path: &Path,
        _password: Option<&DocumentPassword>,
    ) -> Result<DocumentInfo, SourceError> {
        let (kind, bytes) = load(path)?;
        let content_hash = content_hash(&bytes);
        let (title, sections) = if kind == FormatKind::Epub {
            let book = open_book(bytes)?;
            (book.title, book.chapters.len())
        } else {
            let document = flow_document(kind, bytes)?;
            let kinds: Vec<_> = document
                .segments
                .iter()
                .map(|segment| segment.kind)
                .collect();
            (document.title, flow_sections(&kinds).len())
        };
        Ok(DocumentInfo {
            content_hash,
            format: document_format(kind),
            title,
            section_kind: section_kind(kind),
            section_count: u32::try_from(sections).map_err(|_| SourceError::Unreadable)?,
        })
    }

    fn extract_section(
        &self,
        path: &Path,
        section: u32,
        _password: Option<&DocumentPassword>,
    ) -> Result<Vec<ExtractedBlock>, SourceError> {
        let (kind, bytes) = load(path)?;
        if kind == FormatKind::Epub {
            let segments = open_book(bytes)?.chapter_segments(section)?;
            return Ok(segments.iter().map(Segment::block).collect());
        }
        let document = flow_document(kind, bytes)?;
        let kinds: Vec<_> = document
            .segments
            .iter()
            .map(|segment| segment.kind)
            .collect();
        let range = flow_sections(&kinds)
            .get(section_index(section)?)
            .cloned()
            .ok_or(SourceError::SectionOutOfRange)?;
        Ok(document
            .segments
            .get(range)
            .unwrap_or_default()
            .iter()
            .map(Segment::block)
            .collect())
    }
}

impl PageRenderer for FormatSource {
    fn render_section(
        &self,
        _path: &Path,
        _section: u32,
        _width_px: u32,
        _password: Option<&DocumentPassword>,
    ) -> Result<RenderedPage, SourceError> {
        Err(SourceError::BackendUnavailable)
    }

    fn embedded_image(
        &self,
        path: &Path,
        section: u32,
        figure: u32,
        width_px: u32,
    ) -> Result<RenderedPage, SourceError> {
        let (kind, bytes) = load(path)?;
        if kind != FormatKind::Epub {
            return Err(SourceError::BackendUnavailable);
        }
        let image = open_book(bytes)?
            .chapter_image(section, figure)?
            .ok_or(SourceError::BackendUnavailable)?;
        crate::picture::fit_png(&image, width_px).ok_or(SourceError::BackendUnavailable)
    }
}
