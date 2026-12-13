#![allow(clippy::expect_used)]

mod common;

use std::io::Read as _;
use std::path::{Path, PathBuf};

use common::{DOCX, EPUB, all_blocks, fixture};
use iris_domain::document::BlockKind;
use iris_domain::language::LanguageCode;
use iris_domain::ports::{BlockTranslation, DocumentWriter, SourceError, WriteError};
use iris_domain::table::{TableCell, TableGrid};
use iris_formats::FormatWriter;

const TARGET: &str = "es";

fn translation(section: u32, order: u32, text: &str) -> BlockTranslation {
    BlockTranslation {
        section,
        order,
        text: Some(text.to_owned()),
    }
}

fn write_copy(name: &str, translations: &[BlockTranslation]) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("tempdir");
    let output = dir.path().join(name);
    FormatWriter::new()
        .write_translated(
            &fixture(name),
            &output,
            &LanguageCode::parse(TARGET).expect("language"),
            translations,
        )
        .expect("write");
    (dir, output)
}

fn try_write(name: &str, translations: &[BlockTranslation]) -> Result<(), WriteError> {
    let dir = tempfile::tempdir().expect("tempdir");
    FormatWriter::new().write_translated(
        &fixture(name),
        &dir.path().join(name),
        &LanguageCode::parse(TARGET).expect("language"),
        translations,
    )
}

fn entry(path: &Path, name: &str) -> Vec<u8> {
    let file = std::fs::File::open(path).expect("open");
    let mut archive = zip::ZipArchive::new(file).expect("zip");
    let mut bytes = Vec::new();
    archive
        .by_name(name)
        .expect("entry")
        .read_to_end(&mut bytes)
        .expect("read");
    bytes
}

fn entry_text(path: &Path, name: &str) -> String {
    String::from_utf8(entry(path, name)).expect("utf8")
}

fn expected_after(
    original: &[Vec<iris_domain::library::ExtractedBlock>],
    replaced: &[(usize, usize, &str)],
) -> Vec<Vec<iris_domain::library::ExtractedBlock>> {
    let mut expected = original.to_vec();
    for (section, order, text) in replaced {
        expected[*section][*order].text = (*text).to_owned();
    }
    expected
}

#[test]
fn docx_translated_paragraphs_replace_text_and_keep_order_kinds_and_other_blocks() {
    let heading = "Jardines de marea";
    let split_runs = "Las plantas de marisma crecen donde el mar llega dos veces al día.";
    let (_dir, output) = write_copy(
        DOCX,
        &[translation(0, 0, heading), translation(0, 1, split_runs)],
    );
    let original = all_blocks(&fixture(DOCX));
    assert_eq!(
        all_blocks(&output),
        expected_after(&original, &[(0, 0, heading), (0, 1, split_runs)])
    );
}

#[test]
fn docx_translation_drops_the_split_runs_of_the_paragraph() {
    let (_dir, output) = write_copy(DOCX, &[translation(0, 2, "Cada primavera.")]);
    let document = entry_text(&output, "word/document.xml");
    assert!(document.contains("Cada primavera."));
    assert!(!document.contains(">spr<"));
    assert!(!document.contains(">ing<"));
}

#[test]
fn docx_missing_translation_keeps_the_original_paragraph() {
    let (_dir, output) = write_copy(
        DOCX,
        &[BlockTranslation {
            section: 0,
            order: 1,
            text: None,
        }],
    );
    assert_eq!(all_blocks(&output), all_blocks(&fixture(DOCX)));
}

#[test]
fn docx_round_trip_keeps_images_numbering_and_inline_drawings() {
    let (_dir, output) = write_copy(
        DOCX,
        &[translation(1, 0, "Un marcador muestra la pleamar.")],
    );
    let source = fixture(DOCX);
    assert_eq!(
        entry(&output, "word/media/pixel.png"),
        entry(&source, "word/media/pixel.png")
    );
    assert_eq!(
        entry(&output, "word/numbering.xml"),
        entry(&source, "word/numbering.xml")
    );
    let document = entry_text(&output, "word/document.xml");
    assert!(document.contains("r:embed=\"rIdImage\""));
    assert!(document.contains("Un marcador muestra la pleamar."));
}

#[test]
fn docx_round_trip_sets_the_document_language_to_the_target() {
    let (_dir, output) = write_copy(DOCX, &[]);
    assert!(entry_text(&output, "word/styles.xml").contains("<w:lang w:val=\"es\"/>"));
    assert!(entry_text(&output, "docProps/core.xml").contains("<dc:language>es</dc:language>"));
}

fn grid(header_rows: usize, rows: &[&[&str]]) -> String {
    TableGrid {
        header_rows,
        rows: rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|text| TableCell {
                        text: (*text).to_owned(),
                    })
                    .collect()
            })
            .collect(),
    }
    .to_json()
}

#[test]
fn docx_table_translation_replaces_each_cell() {
    let translated = grid(
        1,
        &[
            &["Planta", "Tolerancia a la sal"],
            &["Salicornia", "Alta"],
            &["Lavanda de mar", "Media"],
        ],
    );
    let (_dir, output) = write_copy(DOCX, &[translation(0, 7, &translated)]);
    let blocks = all_blocks(&output);
    assert_eq!(blocks[0][7].kind, BlockKind::Table);
    assert_eq!(blocks[0][7].text, translated);
}

#[test]
fn docx_table_translation_with_another_shape_is_rejected() {
    let translated = grid(1, &[&["Planta"]]);
    assert_eq!(
        try_write(DOCX, &[translation(0, 7, &translated)]),
        Err(WriteError::InvalidTranslation {
            section: 0,
            order: 7
        })
    );
}

#[test]
fn docx_block_outside_its_section_is_unknown() {
    assert_eq!(
        try_write(DOCX, &[translation(0, 12, "x")]),
        Err(WriteError::UnknownBlock {
            section: 0,
            order: 12
        })
    );
    assert_eq!(
        try_write(DOCX, &[translation(9, 0, "x")]),
        Err(WriteError::UnknownBlock {
            section: 9,
            order: 0
        })
    );
}

#[test]
fn docx_untranslated_copy_extracts_identically() {
    let (_dir, output) = write_copy(DOCX, &[]);
    assert_eq!(all_blocks(&output), all_blocks(&fixture(DOCX)));
}

#[test]
fn epub_translated_paragraph_replaces_text_and_keeps_other_blocks() {
    let text = "El farero subió los noventa escalones antes del alba.";
    let (_dir, output) = write_copy(EPUB, &[translation(0, 1, text)]);
    let original = all_blocks(&fixture(EPUB));
    assert_eq!(
        all_blocks(&output),
        expected_after(&original, &[(0, 1, text)])
    );
}

#[test]
fn epub_untouched_chapters_and_resources_are_copied_byte_for_byte() {
    let (_dir, output) = write_copy(EPUB, &[translation(0, 1, "Hola.")]);
    let source = fixture(EPUB);
    for name in [
        "OEBPS/ch2.xhtml",
        "OEBPS/pixel.png",
        "OEBPS/style.css",
        "OEBPS/nav.xhtml",
    ] {
        assert_eq!(entry(&output, name), entry(&source, name), "{name}");
    }
}

#[test]
fn epub_mimetype_stays_first_and_uncompressed() {
    let (_dir, output) = write_copy(EPUB, &[translation(0, 1, "Hola.")]);
    let file = std::fs::File::open(&output).expect("open");
    let mut archive = zip::ZipArchive::new(file).expect("zip");
    let first = archive.by_index(0).expect("first");
    assert_eq!(first.name().expect("name"), "mimetype");
    assert_eq!(first.compression(), zip::CompressionMethod::Stored);
}

#[test]
fn epub_round_trip_sets_package_and_chapter_language() {
    let (_dir, output) = write_copy(EPUB, &[translation(0, 1, "Hola.")]);
    assert!(entry_text(&output, "OEBPS/content.opf").contains("<dc:language>es</dc:language>"));
    let chapter = entry_text(&output, "OEBPS/ch1.xhtml");
    assert!(chapter.contains("lang=\"es\""));
    assert!(chapter.contains("xml:lang=\"es\""));
}

#[test]
fn epub_note_reference_survives_paragraph_translation() {
    let text = "Las olas alcanzaron la barandilla a medianoche.";
    let (_dir, output) = write_copy(EPUB, &[translation(1, 1, text)]);
    assert_eq!(all_blocks(&output)[1][1].text, text);
    assert!(entry_text(&output, "OEBPS/ch2.xhtml").contains("epub:type=\"noteref\""));
}

#[test]
fn epub_table_translation_replaces_each_cell() {
    let translated = grid(1, &[&["Hora", "Viento"], &["Medianoche", "Temporal"]]);
    let (_dir, output) = write_copy(EPUB, &[translation(1, 3, &translated)]);
    assert_eq!(all_blocks(&output)[1][3].text, translated);
}

#[test]
fn epub_figure_alt_text_cannot_be_rewritten() {
    assert_eq!(
        try_write(EPUB, &[translation(0, 6, "Una lámpara")]),
        Err(WriteError::InvalidTranslation {
            section: 0,
            order: 6
        })
    );
}

#[test]
fn epub_chapter_past_the_spine_is_unknown() {
    assert_eq!(
        try_write(EPUB, &[translation(2, 0, "x")]),
        Err(WriteError::UnknownBlock {
            section: 2,
            order: 0
        })
    );
}

#[test]
fn only_docx_and_epub_can_be_written() {
    let writer = FormatWriter::new();
    let writable: Vec<bool> = [
        "a.docx", "a.epub", "a.odt", "a.md", "a.txt", "a.html", "a.pdf",
    ]
    .iter()
    .map(|name| writer.can_write(Path::new(name)))
    .collect();
    assert_eq!(writable, [true, true, false, false, false, false, false]);
}

#[test]
fn writing_a_flow_format_is_unsupported() {
    assert_eq!(
        try_write(common::MARKDOWN, &[]),
        Err(WriteError::Unsupported)
    );
}

#[test]
fn missing_source_is_reported_as_not_found() {
    let dir = tempfile::tempdir().expect("tempdir");
    let result = FormatWriter::new().write_translated(
        &dir.path().join("absent.docx"),
        &dir.path().join("out.docx"),
        &LanguageCode::parse(TARGET).expect("language"),
        &[],
    );
    assert_eq!(result, Err(WriteError::Source(SourceError::NotFound)));
}
