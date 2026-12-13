#![allow(clippy::unwrap_used)]

mod support;

use iris_domain::book::{BookBlock, BookHeading, ExportImage, ExportLayout};
use iris_domain::document::BlockKind;
use iris_domain::ports::ExportError;
use iris_export::markdown;
use support::{book, chapter, figure, paragraph, table_json};

fn render(blocks: Vec<BookBlock>, layout: ExportLayout) -> String {
    markdown::render(&book(vec![chapter(None, blocks)]), layout).unwrap()
}

fn body(blocks: Vec<BookBlock>) -> String {
    let rendered = render(blocks, ExportLayout::TranslationOnly);
    rendered
        .strip_prefix("# El libro\n\n*Ana Autora*\n\n")
        .unwrap()
        .to_owned()
}

#[test]
fn renders_title_author_chapters_and_sub_headings() {
    let rendered = markdown::render(
        &book(vec![
            chapter(Some("Uno"), vec![paragraph("Primero.")]),
            chapter(
                Some("Dos"),
                vec![
                    BookBlock::new(BlockKind::Heading, "Sección"),
                    paragraph("Segundo."),
                ],
            ),
        ]),
        ExportLayout::TranslationOnly,
    )
    .unwrap();

    assert_eq!(
        rendered,
        "# El libro\n\n*Ana Autora*\n\n## Uno\n\nPrimero.\n\n## Dos\n\n### Sección\n\nSegundo.\n"
    );
}

#[test]
fn omits_author_line_when_there_is_no_author() {
    let mut untitled = book(vec![chapter(None, vec![paragraph("Texto.")])]);
    untitled.author = None;

    let rendered = markdown::render(&untitled, ExportLayout::TranslationOnly).unwrap();

    assert_eq!(rendered, "# El libro\n\nTexto.\n");
}

#[test]
fn escapes_inline_markdown_syntax() {
    assert_eq!(
        body(vec![paragraph(
            "a *b* _c_ `d` [e](f) <g> h|i ~j~ \\k &amp; #l !m"
        )]),
        "a \\*b\\* \\_c\\_ \\`d\\` \\[e\\](f) \\<g\\> h\\|i \\~j\\~ \\\\k \\&amp; \\#l !m\n"
    );
}

#[test]
fn escapes_block_markers_at_the_start_of_text() {
    assert_eq!(
        body(vec![
            paragraph("- dash"),
            paragraph("+ plus"),
            paragraph("= equals"),
            paragraph("12. number"),
            paragraph("3) paren"),
        ]),
        "\\- dash\n\n\\+ plus\n\n\\= equals\n\n12\\. number\n\n3\\) paren\n"
    );
}

#[test]
fn collapses_whitespace_inside_prose_blocks() {
    assert_eq!(
        body(vec![paragraph("  one\n\n two\tthree  ")]),
        "one two three\n"
    );
}

#[test]
fn renders_consecutive_list_items_as_one_list() {
    assert_eq!(
        body(vec![
            BookBlock::new(BlockKind::ListItem, "uno"),
            BookBlock::new(BlockKind::ListItem, "dos"),
            paragraph("fin"),
        ]),
        "- uno\n- dos\n\nfin\n"
    );
}

#[test]
fn renders_quotes() {
    assert_eq!(
        body(vec![BookBlock::new(BlockKind::Quote, "cita")]),
        "> cita\n"
    );
}

#[test]
fn renders_code_in_a_fence_longer_than_any_backtick_run() {
    assert_eq!(
        body(vec![BookBlock::new(
            BlockKind::Code,
            "let a = ```x```;\n*b*"
        )]),
        "````\nlet a = ```x```;\n*b*\n````\n"
    );
}

#[test]
fn renders_formulas_as_code_blocks() {
    assert_eq!(
        body(vec![BookBlock::new(BlockKind::Formula, "E = mc^2")]),
        "```\nE = mc^2\n```\n"
    );
}

#[test]
fn renders_tables_as_pipe_tables() {
    let table = BookBlock::new(
        BlockKind::Table,
        table_json(1, &[&["Nombre", "Valor|x"], &["a", "1"], &["b"]]),
    );

    assert_eq!(
        body(vec![table]),
        "| Nombre | Valor\\|x |\n| --- | --- |\n| a | 1 |\n| b |  |\n"
    );
}

#[test]
fn table_without_header_rows_gets_an_empty_header() {
    let table = BookBlock::new(BlockKind::Table, table_json(0, &[&["a", "b"]]));

    assert_eq!(body(vec![table]), "|  |  |\n| --- | --- |\n| a | b |\n");
}

#[test]
fn table_with_invalid_grid_falls_back_to_text() {
    let table = BookBlock::new(BlockKind::Table, "a | b");

    assert_eq!(body(vec![table]), "a \\| b\n");
}

#[test]
fn bilingual_layout_shows_the_original_in_italics_under_each_block() {
    let mut titled = chapter(
        Some("Uno"),
        vec![
            paragraph("Hola").with_original("Hello"),
            BookBlock::new(BlockKind::ListItem, "rojo").with_original("red"),
            BookBlock::new(BlockKind::Quote, "cita").with_original("quote"),
        ],
    );
    titled.title = Some(BookHeading {
        text: "Uno".to_owned(),
        original: Some("One".to_owned()),
    });

    let rendered = markdown::render(&book(vec![titled]), ExportLayout::Bilingual).unwrap();

    assert_eq!(
        rendered,
        "# El libro\n\n*Ana Autora*\n\n## Uno\n\n*One*\n\nHola\n\n*Hello*\n\n- rojo\\\n  *red*\n\n> cita\n>\n> *quote*\n"
    );
}

#[test]
fn bilingual_table_repeats_the_original_with_italic_cells() {
    let table = BookBlock::new(BlockKind::Table, table_json(1, &[&["Nombre"], &["a"]]))
        .with_original(table_json(1, &[&["Name"], &["a"]]));

    assert_eq!(
        render(vec![table], ExportLayout::Bilingual),
        "# El libro\n\n*Ana Autora*\n\n| Nombre |\n| --- |\n| a |\n\n| *Name* |\n| --- |\n| *a* |\n"
    );
}

#[test]
fn translation_only_layout_omits_originals() {
    assert_eq!(
        body(vec![paragraph("Hola").with_original("Hello")]),
        "Hola\n"
    );
}

#[test]
fn bilingual_layout_skips_originals_equal_to_the_text() {
    assert_eq!(
        render(
            vec![paragraph("Iris").with_original("Iris")],
            ExportLayout::Bilingual
        ),
        "# El libro\n\n*Ana Autora*\n\nIris\n"
    );
}

#[test]
fn figure_embeds_its_png_as_a_data_url_with_the_caption() {
    let rendered = body(vec![figure("Figura 1")]);

    assert!(rendered.starts_with("![Figura 1](data:image/png;base64,iVBORw0KGgo"));
    assert!(rendered.ends_with(")\n\nFigura 1\n"));
}

#[test]
fn figure_without_image_renders_its_text() {
    assert_eq!(
        body(vec![BookBlock::new(BlockKind::Figure, "Figura 1")]),
        "Figura 1\n"
    );
}

#[test]
fn rejects_images_that_are_not_png() {
    let broken = BookBlock::new(BlockKind::Figure, "x").with_image(ExportImage {
        png: b"GIF89a".to_vec(),
        width_px: 1,
        height_px: 1,
    });

    assert_eq!(
        markdown::render(
            &book(vec![chapter(None, vec![broken])]),
            ExportLayout::TranslationOnly
        ),
        Err(ExportError::InvalidImage)
    );
}

#[test]
fn untranslated_paragraphs_are_marked_in_italics() {
    assert_eq!(
        body(vec![paragraph("Hello there").marked_untranslated()]),
        "*Hello there*\n"
    );
}
