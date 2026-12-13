#![allow(clippy::unwrap_used)]

mod support;

use iris_domain::book::{BookBlock, BookHeading, ExportLayout};
use iris_domain::document::BlockKind;
use iris_export::html;
use support::{HOSTILE_TEXT, book, chapter, figure, paragraph, table_json};

fn render(blocks: Vec<BookBlock>, layout: ExportLayout) -> String {
    html::render(&book(vec![chapter(Some("Uno"), blocks)]), layout).unwrap()
}

#[test]
fn document_is_standalone_with_inline_css_and_target_language() {
    let rendered = render(vec![paragraph("Hola")], ExportLayout::TranslationOnly);

    assert!(rendered.starts_with("<!DOCTYPE html>\n<html lang=\"es\">"));
    assert!(rendered.contains("<meta charset=\"utf-8\">"));
    assert!(rendered.contains("<title>El libro</title>"));
    assert!(rendered.contains("<style>"));
    assert!(rendered.contains("default-src 'none'"));
    assert!(rendered.trim_end().ends_with("</html>"));
}

#[test]
fn document_references_no_external_resources() {
    let rendered = render(
        vec![paragraph("https://example.com"), figure("Figura")],
        ExportLayout::TranslationOnly,
    );

    assert!(!rendered.contains("<link"));
    assert!(!rendered.contains("<script"));
    assert!(!rendered.contains("src=\"http"));
    assert!(!rendered.contains("url("));
    assert_eq!(
        rendered.matches("src=\"").count(),
        rendered.matches("src=\"data:image/png;base64,").count()
    );
}

#[test]
fn renders_title_author_and_chapter_heading() {
    let rendered = render(vec![paragraph("Hola")], ExportLayout::TranslationOnly);

    assert!(rendered.contains("<h1>El libro</h1>\n<p class=\"author\">Ana Autora</p>"));
    assert!(rendered.contains("<section>\n<h2>Uno</h2>\n<p>Hola</p>\n</section>"));
}

#[test]
fn escapes_document_text() {
    let rendered = render(
        vec![paragraph("<script>alert('x')</script> & \"q\"")],
        ExportLayout::TranslationOnly,
    );

    assert!(
        rendered
            .contains("<p>&lt;script&gt;alert(&#39;x&#39;)&lt;/script&gt; &amp; &quot;q&quot;</p>")
    );
    assert!(!rendered.contains("<script>"));
}

#[test]
fn escapes_hostile_text_without_losing_it() {
    let rendered = render(vec![paragraph(HOSTILE_TEXT)], ExportLayout::TranslationOnly);

    assert!(rendered.contains("&lt;label&gt;"));
    assert!(rendered.contains("#panic(&quot;boom&quot;)"));
}

#[test]
fn bilingual_originals_carry_the_source_language() {
    let mut titled = chapter(Some("Uno"), vec![paragraph("Hola").with_original("Hello")]);
    titled.title = Some(BookHeading {
        text: "Uno".to_owned(),
        original: Some("One".to_owned()),
    });

    let rendered = html::render(&book(vec![titled]), ExportLayout::Bilingual).unwrap();

    assert!(rendered.contains("<h2>Uno</h2>\n<p class=\"original\" lang=\"en\">One</p>"));
    assert!(rendered.contains("<p>Hola</p>\n<p class=\"original\" lang=\"en\">Hello</p>"));
}

#[test]
fn translation_only_omits_originals() {
    let rendered = render(
        vec![paragraph("Hola").with_original("Hello")],
        ExportLayout::TranslationOnly,
    );

    assert!(!rendered.contains("Hello"));
}

#[test]
fn renders_block_kinds_with_semantic_elements() {
    let rendered = render(
        vec![
            BookBlock::new(BlockKind::Heading, "Sección"),
            BookBlock::new(BlockKind::ListItem, "a"),
            BookBlock::new(BlockKind::ListItem, "b"),
            BookBlock::new(BlockKind::Quote, "cita"),
            BookBlock::new(BlockKind::Code, "if a < b {\n}"),
            BookBlock::new(BlockKind::Footnote, "nota"),
        ],
        ExportLayout::TranslationOnly,
    );

    assert!(rendered.contains("<h3>Sección</h3>"));
    assert!(rendered.contains("<ul>\n<li>a</li>\n<li>b</li>\n</ul>"));
    assert!(rendered.contains("<blockquote><p>cita</p></blockquote>"));
    assert!(rendered.contains("<pre><code>if a &lt; b {\n}</code></pre>"));
    assert!(rendered.contains("<p class=\"note\">nota</p>"));
}

#[test]
fn renders_tables_with_header_and_body() {
    let rendered = render(
        vec![BookBlock::new(
            BlockKind::Table,
            table_json(1, &[&["Nombre", "<v>"], &["a", "1"]]),
        )],
        ExportLayout::TranslationOnly,
    );

    assert!(rendered.contains(
        "<table>\n<thead>\n<tr><th>Nombre</th><th>&lt;v&gt;</th></tr>\n</thead>\n<tbody>\n<tr><td>a</td><td>1</td></tr>\n</tbody>\n</table>"
    ));
}

#[test]
fn bilingual_table_repeats_the_original_table() {
    let rendered = render(
        vec![
            BookBlock::new(BlockKind::Table, table_json(0, &[&["uno"]]))
                .with_original(table_json(0, &[&["one"]])),
        ],
        ExportLayout::Bilingual,
    );

    assert!(rendered.contains(
        "<table class=\"original\" lang=\"en\">\n<tbody>\n<tr><td>one</td></tr>\n</tbody>\n</table>"
    ));
}

#[test]
fn embeds_figures_as_data_urls_with_dimensions_and_caption() {
    let rendered = render(vec![figure("Figura <1>")], ExportLayout::TranslationOnly);

    assert!(rendered.contains("<figure><img src=\"data:image/png;base64,iVBORw0KGgo"));
    assert!(rendered.contains("width=\"4\" height=\"2\" alt=\"Figura &lt;1&gt;\" />"));
    assert!(rendered.contains("<figcaption>Figura &lt;1&gt;</figcaption></figure>"));
}

#[test]
fn untranslated_paragraphs_are_marked_in_the_source_language() {
    let rendered = render(
        vec![paragraph("Hello there").marked_untranslated()],
        ExportLayout::TranslationOnly,
    );

    assert!(rendered.contains("<p class=\"untranslated\" lang=\"en\">Hello there</p>"));
    assert!(rendered.contains(".untranslated{"));
}
