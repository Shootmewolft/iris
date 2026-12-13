#![allow(clippy::unwrap_used)]

mod support;

use std::sync::Arc;

use iris_domain::book::{BookIr, ExportFormat, ExportLayout};
use iris_domain::ports::{Clock, ExportError, Exporter};
use iris_domain::translation::Timestamp;
use iris_export::FileExporter;
use support::{book, chapter, paragraph};

struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> Timestamp {
        Timestamp(0)
    }
}

fn sample() -> BookIr {
    book(vec![chapter(Some("Uno"), vec![paragraph("Hola")])])
}

fn export(format: ExportFormat) -> Vec<u8> {
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join(format!("book.{}", format.extension()));
    FileExporter::new(Arc::new(FixedClock))
        .export(&sample(), format, ExportLayout::TranslationOnly, &output)
        .unwrap();
    std::fs::read(output).unwrap()
}

#[test]
fn writes_markdown_files() {
    assert!(export(ExportFormat::Markdown).starts_with(b"# El libro\n"));
}

#[test]
fn writes_html_files() {
    assert!(export(ExportFormat::Html).starts_with(b"<!DOCTYPE html>"));
}

#[test]
fn writes_epub_files() {
    let bytes = export(ExportFormat::Epub);

    assert!(bytes.starts_with(b"PK"));
    assert_eq!(&bytes[30..38], b"mimetype");
}

#[test]
fn writes_pdf_files() {
    assert!(export(ExportFormat::Pdf).starts_with(b"%PDF-"));
}

#[test]
fn reports_write_failures() {
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("missing").join("book.md");

    let result = FileExporter::new(Arc::new(FixedClock)).export(
        &sample(),
        ExportFormat::Markdown,
        ExportLayout::TranslationOnly,
        &output,
    );

    assert_eq!(result, Err(ExportError::Write));
    assert!(!output.exists());
}
