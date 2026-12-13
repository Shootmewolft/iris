#![allow(dead_code)]

use std::path::{Path, PathBuf};

use iris_domain::document::BlockKind;
use iris_domain::library::ExtractedBlock;
use iris_domain::ports::DocumentSource;
use iris_pdf::{PDFIUM_DIR_ENV, PdfiumSource};

pub const FIXTURE_DOCS: [&str; 3] = ["prose", "technical", "academic"];
pub const PDF_EXTENSION: &str = "pdf";

pub fn phase0_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/phase0")
}

pub fn phase0_pdf(doc: &str) -> PathBuf {
    phase0_dir().join(doc).with_extension(PDF_EXTENSION)
}

pub fn figures_pdf() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/figures/figures")
        .with_extension(PDF_EXTENSION)
}

pub fn crate_fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

pub fn source() -> Option<PdfiumSource> {
    let configured = std::env::var_os(PDFIUM_DIR_ENV).is_some_and(|value| !value.is_empty());
    if !configured {
        eprintln!("note: {PDFIUM_DIR_ENV} is not set; skipping PDFium-backed test");
        return None;
    }
    Some(PdfiumSource::from_env().expect("PDFium library loads from IRIS_PDFIUM_DIR"))
}

pub fn extract_document(source: &PdfiumSource, doc: &str) -> Vec<Vec<ExtractedBlock>> {
    extract_path(source, &phase0_pdf(doc))
}

pub fn extract_path(source: &PdfiumSource, path: &Path) -> Vec<Vec<ExtractedBlock>> {
    let info = source.probe(path, None).expect("fixture probes");
    (0..info.section_count)
        .map(|page| {
            source
                .extract_section(path, page, None)
                .expect("page extracts")
        })
        .collect()
}

pub fn kind_name(kind: BlockKind) -> &'static str {
    match kind {
        BlockKind::Heading => "heading",
        BlockKind::Paragraph => "paragraph",
        BlockKind::ListItem => "list_item",
        BlockKind::Caption => "caption",
        BlockKind::Footnote => "footnote",
        BlockKind::Quote => "quote",
        BlockKind::Table => "table",
        BlockKind::Figure => "figure",
        BlockKind::Code => "code",
        BlockKind::Formula => "formula",
        BlockKind::Reference => "reference",
    }
}
