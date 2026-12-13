#![allow(clippy::unwrap_used)]

mod support;

use std::io::{Cursor, Read};

use iris_domain::book::{BookBlock, BookIr, ExportLayout};
use iris_domain::translation::Timestamp;
use iris_export::epub;
use support::{book, chapter, figure, paragraph, png_bytes};
use zip::CompressionMethod;
use zip::ZipArchive;

const MODIFIED: Timestamp = Timestamp(1_797_083_130);

fn sample() -> BookIr {
    book(vec![
        chapter(None, vec![paragraph("Prólogo")]),
        chapter(
            Some("Uno & <dos>"),
            vec![paragraph("Hola").with_original("Hello"), figure("Figura")],
        ),
    ])
}

fn archive(book: &BookIr, layout: ExportLayout) -> ZipArchive<Cursor<Vec<u8>>> {
    ZipArchive::new(Cursor::new(epub::render(book, layout, MODIFIED).unwrap())).unwrap()
}

fn entry(archive: &mut ZipArchive<Cursor<Vec<u8>>>, name: &str) -> String {
    let mut text = String::new();
    archive
        .by_name(name)
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    text
}

#[test]
fn mimetype_is_the_first_entry_and_stored_uncompressed() {
    let mut zip = archive(&sample(), ExportLayout::TranslationOnly);
    let mut first = zip.by_index(0).unwrap();
    let mut content = String::new();
    first.read_to_string(&mut content).unwrap();

    assert_eq!(first.name().unwrap(), "mimetype");
    assert_eq!(first.compression(), CompressionMethod::Stored);
    assert_eq!(content, "application/epub+zip");
}

#[test]
fn mimetype_has_no_extra_field_so_readers_can_sniff_it() {
    let bytes = epub::render(&sample(), ExportLayout::TranslationOnly, MODIFIED).unwrap();

    assert_eq!(&bytes[30..38], b"mimetype");
    assert_eq!(&bytes[38..58], b"application/epub+zip");
}

#[test]
fn container_points_to_the_package_document() {
    let mut zip = archive(&sample(), ExportLayout::TranslationOnly);

    assert!(entry(&mut zip, "META-INF/container.xml").contains(
        "<rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/>"
    ));
}

#[test]
fn package_declares_metadata_in_the_target_language() {
    let mut zip = archive(&sample(), ExportLayout::TranslationOnly);
    let opf = entry(&mut zip, "OEBPS/content.opf");

    assert!(opf.contains("<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"book-id\" xml:lang=\"es\">"));
    assert!(opf.contains("<dc:title>El libro</dc:title>"));
    assert!(opf.contains("<dc:creator>Ana Autora</dc:creator>"));
    assert!(opf.contains("<dc:language>es</dc:language>"));
    assert!(opf.contains("<dc:identifier id=\"book-id\">urn:iris:"));
    assert!(opf.contains("<meta property=\"dcterms:modified\">2026-12-12T13:45:30Z</meta>"));
}

#[test]
fn identifier_is_stable_for_the_same_book() {
    let mut first = archive(&sample(), ExportLayout::TranslationOnly);
    let mut second = archive(&sample(), ExportLayout::TranslationOnly);

    assert_eq!(
        entry(&mut first, "OEBPS/content.opf"),
        entry(&mut second, "OEBPS/content.opf")
    );
}

#[test]
fn package_manifest_and_spine_list_every_document_in_order() {
    let mut zip = archive(&sample(), ExportLayout::TranslationOnly);
    let opf = entry(&mut zip, "OEBPS/content.opf");

    assert!(opf.contains("<item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>"));
    assert!(opf.contains("<item id=\"style\" href=\"style.css\" media-type=\"text/css\"/>"));
    assert!(opf.contains(
        "<item id=\"title\" href=\"title.xhtml\" media-type=\"application/xhtml+xml\"/>"
    ));
    assert!(opf.contains(
        "<item id=\"chapter-1\" href=\"chapter-1.xhtml\" media-type=\"application/xhtml+xml\"/>"
    ));
    assert!(opf.contains(
        "<item id=\"chapter-2\" href=\"chapter-2.xhtml\" media-type=\"application/xhtml+xml\"/>"
    ));
    assert!(
        opf.contains("<item id=\"image-1\" href=\"images/image-1.png\" media-type=\"image/png\"/>")
    );
    assert!(opf.contains("<spine>\n<itemref idref=\"title\"/>\n<itemref idref=\"chapter-1\"/>\n<itemref idref=\"chapter-2\"/>\n</spine>"));
}

#[test]
fn navigation_lists_chapters_and_labels_untitled_ones_with_the_book_title() {
    let mut zip = archive(&sample(), ExportLayout::TranslationOnly);
    let nav = entry(&mut zip, "OEBPS/nav.xhtml");

    assert!(nav.contains("<nav epub:type=\"toc\" id=\"toc\">"));
    assert!(nav.contains("<li><a href=\"chapter-1.xhtml\">El libro</a></li>"));
    assert!(nav.contains("<li><a href=\"chapter-2.xhtml\">Uno &amp; &lt;dos&gt;</a></li>"));
}

#[test]
fn chapters_are_escaped_xhtml_in_the_target_language() {
    let mut zip = archive(&sample(), ExportLayout::TranslationOnly);
    let chapter = entry(&mut zip, "OEBPS/chapter-2.xhtml");

    assert!(chapter.starts_with("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>"));
    assert!(chapter.contains("<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\" lang=\"es\" xml:lang=\"es\">"));
    assert!(chapter.contains("<link rel=\"stylesheet\" type=\"text/css\" href=\"style.css\"/>"));
    assert!(chapter.contains("<h2>Uno &amp; &lt;dos&gt;</h2>"));
    assert!(chapter.contains("<img src=\"images/image-1.png\""));
    assert!(!chapter.contains("Hello"));
}

#[test]
fn bilingual_chapters_carry_originals_in_the_source_language() {
    let mut zip = archive(&sample(), ExportLayout::Bilingual);
    let chapter = entry(&mut zip, "OEBPS/chapter-2.xhtml");

    assert!(chapter.contains("<p class=\"original\" lang=\"en\" xml:lang=\"en\">Hello</p>"));
}

#[test]
fn images_are_packaged_as_files() {
    let mut zip = archive(&sample(), ExportLayout::TranslationOnly);
    let mut bytes = Vec::new();
    zip.by_name("OEBPS/images/image-1.png")
        .unwrap()
        .read_to_end(&mut bytes)
        .unwrap();

    assert_eq!(bytes, png_bytes());
}

#[test]
fn title_page_shows_title_and_author() {
    let mut zip = archive(&sample(), ExportLayout::TranslationOnly);
    let title = entry(&mut zip, "OEBPS/title.xhtml");

    assert!(title.contains("<h1>El libro</h1>"));
    assert!(title.contains("<p class=\"author\">Ana Autora</p>"));
}

#[test]
fn book_without_author_omits_the_creator() {
    let mut anonymous = book(vec![chapter(
        None,
        vec![BookBlock::new(
            iris_domain::document::BlockKind::Paragraph,
            "x",
        )],
    )]);
    anonymous.author = None;
    let mut zip = archive(&anonymous, ExportLayout::TranslationOnly);

    assert!(!entry(&mut zip, "OEBPS/content.opf").contains("dc:creator"));
}

#[test]
fn modified_date_handles_leap_days() {
    let bytes = epub::render(
        &sample(),
        ExportLayout::TranslationOnly,
        Timestamp(1_709_251_199),
    )
    .unwrap();
    let mut zip = ZipArchive::new(Cursor::new(bytes)).unwrap();

    assert!(
        entry(&mut zip, "OEBPS/content.opf")
            .contains("<meta property=\"dcterms:modified\">2024-02-29T23:59:59Z</meta>")
    );
}
