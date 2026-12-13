use iris_domain::book::{BookBlock, BookChapter, ExportImage, ExportLayout};
use iris_domain::document::BlockKind;
use iris_domain::language::LanguageCode;
use iris_domain::table::TableGrid;

use crate::content::{
    Item, column_count, is_allowed_char, is_note, is_verbatim, items, original_of, padded_row,
    prose, shown_original, table, verbatim,
};

pub(crate) const STYLESHEET: &str = "body{margin:0;background:#fbfaf7;color:#1f1d1a;font-family:Georgia,'Times New Roman',serif;line-height:1.6}\
main{max-width:42rem;margin:0 auto;padding:2.5rem 1.25rem}\
h1,h2,h3{line-height:1.25}\
h1{font-size:2rem;margin:0 0 .5rem}\
h2{font-size:1.5rem;margin:2.5rem 0 1rem}\
h3{font-size:1.2rem;margin:1.75rem 0 .75rem}\
.author{font-style:italic;color:#5c574f;margin:0 0 2rem}\
.original{font-style:italic;color:#5c574f;font-size:.95em}\
.note{font-size:.9em;color:#3d3a35}\
blockquote{margin:1rem 0;padding-left:1rem;border-left:3px solid #d8d2c6}\
pre{white-space:pre-wrap;background:#f1eee8;padding:.75rem;border-radius:4px;font-family:'DejaVu Sans Mono',Menlo,Consolas,monospace;font-size:.9em}\
table{border-collapse:collapse;margin:1rem 0;width:100%}\
th,td{border:1px solid #d8d2c6;padding:.35rem .5rem;text-align:left;vertical-align:top}\
figure{margin:1.5rem 0;text-align:center}\
img{max-width:100%;height:auto}\
figcaption{font-size:.9em;color:#5c574f}\
.untranslated{color:#5c574f;border-left:3px dotted #c9c5d1;padding-left:.75rem}";

const CLASS_ORIGINAL: &str = "original";
const CLASS_NOTE: &str = "note";
const CLASS_UNTRANSLATED: &str = "untranslated";
const CLASS_AUTHOR: &str = "author";
const LINE_BREAK: &str = "\n";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Flavor {
    Html,
    Xhtml,
}

impl Flavor {
    pub(crate) fn lang_attributes(self, lang: &LanguageCode) -> String {
        let code = lang.as_str();
        match self {
            Flavor::Html => format!(" lang=\"{code}\""),
            Flavor::Xhtml => format!(" lang=\"{code}\" xml:lang=\"{code}\""),
        }
    }
}

pub(crate) struct Markup<'a> {
    pub(crate) flavor: Flavor,
    pub(crate) layout: ExportLayout,
    pub(crate) source_lang: &'a LanguageCode,
}

impl Markup<'_> {
    pub(crate) fn title_block(&self, title: &str, author: Option<&str>) -> String {
        let mut lines = vec![format!("<h1>{}</h1>", escape(&prose(title)))];
        if let Some(author) = author {
            lines.push(format!(
                "<p class=\"{CLASS_AUTHOR}\">{}</p>",
                escape(&prose(author))
            ));
        }
        lines.join(LINE_BREAK)
    }

    pub(crate) fn chapter(
        &self,
        chapter: &BookChapter,
        image_source: &mut dyn FnMut(&ExportImage) -> String,
    ) -> String {
        let mut lines = vec!["<section>".to_owned()];
        if let Some(title) = &chapter.title {
            lines.push(format!("<h2>{}</h2>", escape(&prose(&title.text))));
            lines.extend(
                self.original_paragraph(shown_original(title.distinct_original(), self.layout)),
            );
        }
        for item in items(&chapter.blocks) {
            match item {
                Item::List(list) => lines.push(self.list(&list)),
                Item::Single(block) => lines.extend(self.block(block, image_source)),
            }
        }
        lines.push("</section>".to_owned());
        lines.join(LINE_BREAK)
    }

    fn list(&self, list: &[&BookBlock]) -> String {
        let mut lines = vec!["<ul>".to_owned()];
        for block in list {
            let original = original_of(block, self.layout)
                .map(|original| {
                    format!(
                        "<br /><span class=\"{CLASS_ORIGINAL}\"{}>{}</span>",
                        self.source_attributes(),
                        escape(&prose(original))
                    )
                })
                .unwrap_or_default();
            lines.push(format!(
                "<li>{}{original}</li>",
                escape(&prose(&block.text))
            ));
        }
        lines.push("</ul>".to_owned());
        lines.join(LINE_BREAK)
    }

    fn block(
        &self,
        block: &BookBlock,
        image_source: &mut dyn FnMut(&ExportImage) -> String,
    ) -> Vec<String> {
        let original = original_of(block, self.layout);
        let text = escape(&prose(&block.text));
        match block.kind {
            BlockKind::Table => return self.table_block(block, original),
            kind if is_verbatim(kind) => {
                let mut lines = vec![preformatted(&block.text, "")];
                lines.extend(original.map(|original| {
                    preformatted(
                        original,
                        &format!(" class=\"{CLASS_ORIGINAL}\"{}", self.source_attributes()),
                    )
                }));
                return lines;
            }
            _ => {}
        }
        let mut lines = Vec::new();
        match (block.kind, &block.image) {
            (_, Some(image)) => lines.push(figure(&text, image, image_source)),
            (_, None) if text.is_empty() => {}
            (BlockKind::Heading, None) => lines.push(format!("<h3>{text}</h3>")),
            (BlockKind::Quote, None) => {
                lines.push(format!("<blockquote><p>{text}</p></blockquote>"));
            }
            (kind, None) if is_note(kind) => {
                lines.push(format!("<p class=\"{CLASS_NOTE}\">{text}</p>"));
            }
            (_, None) if block.untranslated => lines.push(format!(
                "<p class=\"{CLASS_UNTRANSLATED}\"{}>{text}</p>",
                self.source_attributes()
            )),
            (_, None) => lines.push(format!("<p>{text}</p>")),
        }
        lines.extend(self.original_paragraph(original));
        lines
    }

    fn table_block(&self, block: &BookBlock, original: Option<&str>) -> Vec<String> {
        let Some(grid) = table(&block.text) else {
            let mut lines = vec![format!("<p>{}</p>", escape(&prose(&block.text)))];
            lines.extend(self.original_paragraph(original));
            return lines;
        };
        let mut lines = vec![table_markup(&grid, "")];
        if let Some(original) = original {
            match table(original) {
                Some(original_grid) => lines.push(table_markup(
                    &original_grid,
                    &format!(" class=\"{CLASS_ORIGINAL}\"{}", self.source_attributes()),
                )),
                None => lines.extend(self.original_paragraph(Some(original))),
            }
        }
        lines
    }

    fn original_paragraph(&self, original: Option<&str>) -> Option<String> {
        original.map(|original| {
            format!(
                "<p class=\"{CLASS_ORIGINAL}\"{}>{}</p>",
                self.source_attributes(),
                escape(&prose(original))
            )
        })
    }

    fn source_attributes(&self) -> String {
        self.flavor.lang_attributes(self.source_lang)
    }
}

fn figure(
    caption: &str,
    image: &ExportImage,
    image_source: &mut dyn FnMut(&ExportImage) -> String,
) -> String {
    let figcaption = if caption.is_empty() {
        String::new()
    } else {
        format!("<figcaption>{caption}</figcaption>")
    };
    format!(
        "<figure><img src=\"{}\" width=\"{}\" height=\"{}\" alt=\"{caption}\" />{figcaption}</figure>",
        escape(&image_source(image)),
        image.width_px,
        image.height_px
    )
}

fn preformatted(text: &str, attributes: &str) -> String {
    format!(
        "<pre{attributes}><code>{}</code></pre>",
        escape(verbatim(text))
    )
}

fn table_markup(grid: &TableGrid, attributes: &str) -> String {
    let columns = column_count(grid);
    let header_rows = grid.header_rows.min(grid.rows.len());
    let mut lines = vec![format!("<table{attributes}>")];
    if header_rows > 0 {
        lines.push("<thead>".to_owned());
        lines.extend(
            grid.rows[..header_rows]
                .iter()
                .map(|row| table_row(&padded_row(row, columns), "th")),
        );
        lines.push("</thead>".to_owned());
    }
    lines.push("<tbody>".to_owned());
    lines.extend(
        grid.rows[header_rows..]
            .iter()
            .map(|row| table_row(&padded_row(row, columns), "td")),
    );
    lines.push("</tbody>".to_owned());
    lines.push("</table>".to_owned());
    lines.join(LINE_BREAK)
}

fn table_row(cells: &[&str], tag: &str) -> String {
    let cells: String = cells
        .iter()
        .map(|cell| format!("<{tag}>{}</{tag}>", escape(&prose(cell))))
        .collect();
    format!("<tr>{cells}</tr>")
}

pub(crate) fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for ch in text.chars().filter(|ch| is_allowed_char(*ch)) {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(ch),
        }
    }
    escaped
}
