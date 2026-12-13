#![allow(clippy::expect_used)]

mod common;

use std::io::Write as _;

use common::{DOCX, all_blocks, fixture};
use iris_domain::ports::{DocumentSource, SourceError};
use iris_formats::{EXTRACTOR_VERSION, FormatKind, FormatSource, supported_extensions};

#[test]
fn supported_extensions_cover_every_flow_and_book_format() {
    assert_eq!(
        supported_extensions(),
        &[
            "docx", "epub", "odt", "md", "markdown", "txt", "html", "htm", "xhtml"
        ]
    );
}

#[test]
fn format_kind_ignores_extension_case() {
    assert_eq!(
        FormatKind::from_path(std::path::Path::new("Book.DOCX")),
        Some(FormatKind::Docx)
    );
}

#[test]
fn unknown_extension_is_unreadable() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("notes.rtf");
    std::fs::write(&path, b"{\\rtf1}").expect("write");
    assert_eq!(
        FormatSource::new().probe(&path, None),
        Err(SourceError::Unreadable)
    );
}

#[test]
fn missing_file_is_not_found() {
    let dir = tempfile::tempdir().expect("tempdir");
    assert_eq!(
        FormatSource::new().probe(&dir.path().join("absent.docx"), None),
        Err(SourceError::NotFound)
    );
}

#[test]
fn corrupt_archive_is_unreadable() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("broken.epub");
    let mut file = std::fs::File::create(&path).expect("create");
    file.write_all(b"PK\x03\x04 not really a zip")
        .expect("write");
    assert_eq!(
        FormatSource::new().probe(&path, None),
        Err(SourceError::Unreadable)
    );
}

#[test]
fn section_past_the_end_is_out_of_range() {
    let path = fixture(DOCX);
    let source = FormatSource::new();
    let count = source.probe(&path, None).expect("probe").section_count;
    assert_eq!(
        source.extract_section(&path, count, None),
        Err(SourceError::SectionOutOfRange)
    );
}

#[test]
fn extractor_version_is_exposed() {
    assert_eq!(FormatSource::new().extractor_version(), EXTRACTOR_VERSION);
}

#[test]
fn extraction_is_deterministic_across_runs() {
    for name in [
        common::DOCX,
        common::EPUB,
        common::ODT,
        common::MARKDOWN,
        common::TEXT,
        common::HTML,
    ] {
        let path = fixture(name);
        assert_eq!(all_blocks(&path), all_blocks(&path), "{name}");
    }
}

#[test]
fn content_hash_identifies_file_bytes() {
    let source = FormatSource::new();
    let first = source.probe(&fixture(DOCX), None).expect("probe");
    let second = source.probe(&fixture(common::EPUB), None).expect("probe");
    assert_ne!(first.content_hash, second.content_hash);
    assert_eq!(
        first.content_hash,
        source
            .probe(&fixture(DOCX), None)
            .expect("probe")
            .content_hash
    );
}

#[test]
fn each_file_reports_its_own_format_and_section_kind() {
    use iris_domain::library::{DocumentFormat, SectionKind};
    let source = FormatSource::new();
    let cases = [
        (DOCX, DocumentFormat::Docx, SectionKind::Part),
        (common::EPUB, DocumentFormat::Epub, SectionKind::Chapter),
        (common::ODT, DocumentFormat::Odt, SectionKind::Part),
        (
            common::MARKDOWN,
            DocumentFormat::Markdown,
            SectionKind::Part,
        ),
        (common::TEXT, DocumentFormat::Text, SectionKind::Part),
        (common::HTML, DocumentFormat::Html, SectionKind::Part),
    ];
    for (name, format, section_kind) in cases {
        let info = source.probe(&fixture(name), None).expect("probe");
        assert_eq!(
            (info.format, info.section_kind),
            (format, section_kind),
            "{name}"
        );
    }
}
