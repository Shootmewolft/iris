#![allow(clippy::unwrap_used)]

mod support;

use iris_domain::book::{BookBlock, BookHeading, ExportImage, ExportLayout};
use iris_domain::document::BlockKind;
use iris_domain::ports::ExportError;
use iris_export::pdf;
use support::{HOSTILE_TEXT, book, chapter, figure, paragraph, table_json};

fn compact(text: &str) -> String {
    text.chars().filter(|ch| !ch.is_whitespace()).collect()
}

#[test]
fn renders_a_pdf_file() {
    let bytes = pdf::render(
        &book(vec![chapter(Some("Uno"), vec![paragraph("Hola")])]),
        ExportLayout::TranslationOnly,
    )
    .unwrap();

    assert!(bytes.starts_with(b"%PDF-"));
}

#[test]
fn title_page_and_each_chapter_start_on_their_own_page() {
    let preview = pdf::typeset(
        &book(vec![
            chapter(Some("Uno"), vec![paragraph("Primero")]),
            chapter(Some("Dos"), vec![paragraph("Segundo")]),
        ]),
        ExportLayout::TranslationOnly,
    )
    .unwrap();

    assert_eq!(preview.page_count, 3);
    assert!(preview.pages[0].contains("El libro"));
    assert!(preview.pages[0].contains("Ana Autora"));
    assert!(preview.pages[1].contains("Uno"));
    assert!(preview.pages[1].contains("Primero"));
    assert!(preview.pages[2].contains("Dos"));
}

#[test]
fn document_text_is_never_interpreted_as_typst_code_or_markup() {
    let hostile = book(vec![chapter(
        Some(HOSTILE_TEXT),
        vec![
            paragraph(HOSTILE_TEXT),
            BookBlock::new(BlockKind::ListItem, HOSTILE_TEXT),
            BookBlock::new(BlockKind::Quote, HOSTILE_TEXT),
            BookBlock::new(BlockKind::Code, HOSTILE_TEXT),
            BookBlock::new(BlockKind::Table, table_json(1, &[&[HOSTILE_TEXT]])),
        ],
    )]);

    let preview = pdf::typeset(&hostile, ExportLayout::TranslationOnly).unwrap();
    let text = compact(&preview.pages.concat());

    assert_eq!(text.matches(&compact(HOSTILE_TEXT)).count(), 6);
}

#[test]
fn title_and_author_are_never_interpreted_as_typst_code() {
    let mut hostile = book(vec![chapter(None, vec![paragraph("x")])]);
    hostile.title = HOSTILE_TEXT.to_owned();
    hostile.author = Some("\")#panic(\"author".to_owned());

    let preview = pdf::typeset(&hostile, ExportLayout::TranslationOnly).unwrap();

    assert!(compact(&preview.pages[0]).contains(&compact(HOSTILE_TEXT)));
    assert!(preview.pages[0].contains("#panic"));
}

#[test]
fn control_characters_in_text_do_not_break_typesetting() {
    let preview = pdf::typeset(
        &book(vec![chapter(None, vec![paragraph("a\u{0}b\u{7}c\r\nd")])]),
        ExportLayout::TranslationOnly,
    )
    .unwrap();

    assert!(preview.pages.concat().contains('d'));
}

#[test]
fn bilingual_layout_typesets_originals_under_translations() {
    let mut titled = chapter(Some("Uno"), vec![paragraph("Hola").with_original("Hello")]);
    titled.title = Some(BookHeading {
        text: "Uno".to_owned(),
        original: Some("One".to_owned()),
    });

    let preview = pdf::typeset(&book(vec![titled]), ExportLayout::Bilingual).unwrap();
    let page = compact(&preview.pages[1]);

    assert!(page.contains("UnoOneHolaHello"));
}

#[test]
fn translation_only_layout_omits_originals() {
    let preview = pdf::typeset(
        &book(vec![chapter(
            None,
            vec![paragraph("Hola").with_original("Hello")],
        )]),
        ExportLayout::TranslationOnly,
    )
    .unwrap();

    assert!(!preview.pages.concat().contains("Hello"));
}

#[test]
fn typesets_tables_and_figures() {
    let preview = pdf::typeset(
        &book(vec![chapter(
            None,
            vec![
                BookBlock::new(
                    BlockKind::Table,
                    table_json(1, &[&["Nombre", "Valor"], &["a", "1"]]),
                ),
                figure("Figura uno"),
            ],
        )]),
        ExportLayout::TranslationOnly,
    )
    .unwrap();
    let page = compact(&preview.pages[1]);

    assert!(page.contains("NombreValora1"));
    assert!(page.contains("Figurauno"));
    assert_eq!(preview.image_count, 1);
}

#[test]
fn rejects_images_that_are_not_png() {
    let broken = BookBlock::new(BlockKind::Figure, "x").with_image(ExportImage {
        png: b"not a png".to_vec(),
        width_px: 1,
        height_px: 1,
    });

    assert_eq!(
        pdf::render(
            &book(vec![chapter(None, vec![broken])]),
            ExportLayout::TranslationOnly
        ),
        Err(ExportError::InvalidImage)
    );
}

#[test]
fn untranslated_paragraphs_are_typeset_in_the_original_style() {
    let preview = pdf::typeset(
        &book(vec![chapter(
            None,
            vec![paragraph("Hello there").marked_untranslated()],
        )]),
        ExportLayout::TranslationOnly,
    )
    .unwrap();

    assert!(compact(&preview.pages.concat()).contains("Hellothere"));
}
