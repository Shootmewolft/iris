use iris_domain::book::{BookIr, ExportLayout};
use iris_domain::ports::ExportError;

use crate::content::{data_url, prose, validate_images};
use crate::markup::{Flavor, Markup, STYLESHEET, escape};

const CONTENT_SECURITY_POLICY: &str =
    "default-src 'none'; img-src data:; style-src 'unsafe-inline'";
const LINE_BREAK: &str = "\n";

pub fn render(book: &BookIr, layout: ExportLayout) -> Result<String, ExportError> {
    validate_images(book)?;
    let markup = Markup {
        flavor: Flavor::Html,
        layout,
        source_lang: &book.source_lang,
    };
    let mut body = vec![markup.title_block(&book.title, book.author.as_deref())];
    body.extend(
        book.chapters
            .iter()
            .map(|chapter| markup.chapter(chapter, &mut data_url)),
    );
    Ok(format!(
        "<!DOCTYPE html>\n<html{lang}>\n<head>\n<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
<meta http-equiv=\"Content-Security-Policy\" content=\"{CONTENT_SECURITY_POLICY}\">\n\
<title>{title}</title>\n<style>{STYLESHEET}</style>\n</head>\n<body>\n<main>\n{body}\n</main>\n</body>\n</html>\n",
        lang = Flavor::Html.lang_attributes(&book.target_lang),
        title = escape(&prose(&book.title)),
        body = body.join(LINE_BREAK),
    ))
}
