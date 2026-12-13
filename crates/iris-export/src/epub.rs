use std::io::{Cursor, Write};

use iris_domain::book::{BookChapter, BookIr, ExportImage, ExportLayout};
use iris_domain::document::ContentHasher;
use iris_domain::ports::ExportError;
use iris_domain::translation::Timestamp;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

use crate::content::{prose, validate_images};
use crate::markup::{Flavor, Markup, STYLESHEET, escape};

const MIMETYPE_PATH: &str = "mimetype";
const MIMETYPE: &str = "application/epub+zip";
const CONTAINER_PATH: &str = "META-INF/container.xml";
const CONTENT_DIR: &str = "OEBPS/";
const PACKAGE_FILE: &str = "content.opf";
const NAV_FILE: &str = "nav.xhtml";
const STYLE_FILE: &str = "style.css";
const TITLE_FILE: &str = "title.xhtml";
const NAV_ID: &str = "nav";
const STYLE_ID: &str = "style";
const TITLE_ID: &str = "title";
const CHAPTER_PREFIX: &str = "chapter-";
const IMAGE_PREFIX: &str = "image-";
const IMAGE_DIR: &str = "images/";
const XHTML_EXTENSION: &str = ".xhtml";
const PNG_EXTENSION: &str = ".png";
const XHTML_MEDIA_TYPE: &str = "application/xhtml+xml";
const CSS_MEDIA_TYPE: &str = "text/css";
const PNG_MEDIA_TYPE: &str = "image/png";
const NAV_PROPERTIES: &str = " properties=\"nav\"";
const IDENTIFIER_SCHEME: &str = "urn:iris:";
const FIELD_SEPARATOR: &[u8] = &[0];
const LINE_BREAK: &str = "\n";
const SECONDS_PER_MINUTE: i64 = 60;
const SECONDS_PER_HOUR: i64 = 3_600;
const SECONDS_PER_DAY: i64 = 86_400;
const DAYS_PER_ERA: i64 = 146_097;
const YEARS_PER_ERA: i64 = 400;
const EPOCH_SHIFT_DAYS: i64 = 719_468;
const DAYS_PER_YEAR: i64 = 365;
const DAYS_PER_LEAP_CYCLE: i64 = 1_460;
const DAYS_PER_CENTURY: i64 = 36_524;
const YEARS_PER_LEAP_CYCLE: i64 = 4;
const YEARS_PER_CENTURY: i64 = 100;
const MONTH_SPAN_YEARS: i64 = 5;
const MONTH_SPAN_DAYS: i64 = 153;
const MONTH_SPAN_OFFSET: i64 = 2;
const MARCH_BASED_MONTHS_BEFORE_JANUARY: i64 = 10;
const MARCH: i64 = 3;
const FEBRUARY: i64 = 2;

struct ManifestItem {
    id: String,
    href: String,
    media_type: &'static str,
    properties: &'static str,
}

struct PackagedImage {
    href: String,
    png: Vec<u8>,
}

pub fn render(
    book: &BookIr,
    layout: ExportLayout,
    modified: Timestamp,
) -> Result<Vec<u8>, ExportError> {
    validate_images(book)?;
    let markup = Markup {
        flavor: Flavor::Xhtml,
        layout,
        source_lang: &book.source_lang,
    };
    let mut images: Vec<PackagedImage> = Vec::new();
    let mut chapters = Vec::with_capacity(book.chapters.len());
    for chapter in &book.chapters {
        let mut package_image = |image: &ExportImage| {
            let href = format!(
                "{IMAGE_DIR}{IMAGE_PREFIX}{}{PNG_EXTENSION}",
                images.len() + 1
            );
            images.push(PackagedImage {
                href: href.clone(),
                png: image.png.clone(),
            });
            href
        };
        let body = markup.chapter(chapter, &mut package_image);
        chapters.push(xhtml_document(book, &chapter_label(book, chapter), &body));
    }
    let title_page = xhtml_document(
        book,
        &book.title,
        &markup.title_block(&book.title, book.author.as_deref()),
    );
    let package = package_document(book, chapters.len(), &images, modified);
    let navigation = navigation_document(book);

    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .last_modified_time(DateTime::default());
    let deflated = stored.compression_method(CompressionMethod::Deflated);
    add(&mut writer, MIMETYPE_PATH, MIMETYPE.as_bytes(), stored)?;
    add(
        &mut writer,
        CONTAINER_PATH,
        container().as_bytes(),
        deflated,
    )?;
    add(
        &mut writer,
        &content_path(PACKAGE_FILE),
        package.as_bytes(),
        deflated,
    )?;
    add(
        &mut writer,
        &content_path(NAV_FILE),
        navigation.as_bytes(),
        deflated,
    )?;
    add(
        &mut writer,
        &content_path(STYLE_FILE),
        STYLESHEET.as_bytes(),
        deflated,
    )?;
    add(
        &mut writer,
        &content_path(TITLE_FILE),
        title_page.as_bytes(),
        deflated,
    )?;
    for (index, chapter) in chapters.iter().enumerate() {
        add(
            &mut writer,
            &content_path(&chapter_file(index)),
            chapter.as_bytes(),
            deflated,
        )?;
    }
    for image in &images {
        add(&mut writer, &content_path(&image.href), &image.png, stored)?;
    }
    writer
        .finish()
        .map(Cursor::into_inner)
        .map_err(|_| ExportError::Package)
}

fn add(
    writer: &mut ZipWriter<Cursor<Vec<u8>>>,
    path: &str,
    bytes: &[u8],
    options: SimpleFileOptions,
) -> Result<(), ExportError> {
    writer
        .start_file(path, options)
        .map_err(|_| ExportError::Package)?;
    writer.write_all(bytes).map_err(|_| ExportError::Package)
}

fn content_path(file: &str) -> String {
    format!("{CONTENT_DIR}{file}")
}

fn chapter_id(index: usize) -> String {
    format!("{CHAPTER_PREFIX}{}", index + 1)
}

fn chapter_file(index: usize) -> String {
    format!("{}{XHTML_EXTENSION}", chapter_id(index))
}

fn chapter_label(book: &BookIr, chapter: &BookChapter) -> String {
    chapter
        .title
        .as_ref()
        .map(|title| prose(&title.text))
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| prose(&book.title))
}

fn container() -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
<container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\">\n\
<rootfiles>\n\
<rootfile full-path=\"{CONTENT_DIR}{PACKAGE_FILE}\" media-type=\"application/oebps-package+xml\"/>\n\
</rootfiles>\n\
</container>\n"
    )
}

fn xhtml_document(book: &BookIr, title: &str, body: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n\
<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\"{lang}>\n\
<head>\n<meta charset=\"utf-8\"/>\n<title>{title}</title>\n\
<link rel=\"stylesheet\" type=\"text/css\" href=\"{STYLE_FILE}\"/>\n</head>\n\
<body>\n<main>\n{body}\n</main>\n</body>\n</html>\n",
        lang = Flavor::Xhtml.lang_attributes(&book.target_lang),
        title = escape(&prose(title)),
    )
}

fn navigation_document(book: &BookIr) -> String {
    let entries: Vec<String> = book
        .chapters
        .iter()
        .enumerate()
        .map(|(index, chapter)| {
            format!(
                "<li><a href=\"{}\">{}</a></li>",
                chapter_file(index),
                escape(&chapter_label(book, chapter))
            )
        })
        .collect();
    let body = format!(
        "<nav epub:type=\"toc\" id=\"toc\">\n<h1>{}</h1>\n<ol>\n{}\n</ol>\n</nav>",
        escape(&prose(&book.title)),
        entries.join(LINE_BREAK)
    );
    xhtml_document(book, &book.title, &body)
}

fn package_document(
    book: &BookIr,
    chapter_count: usize,
    images: &[PackagedImage],
    modified: Timestamp,
) -> String {
    let mut manifest = vec![
        ManifestItem {
            id: NAV_ID.to_owned(),
            href: NAV_FILE.to_owned(),
            media_type: XHTML_MEDIA_TYPE,
            properties: NAV_PROPERTIES,
        },
        ManifestItem {
            id: STYLE_ID.to_owned(),
            href: STYLE_FILE.to_owned(),
            media_type: CSS_MEDIA_TYPE,
            properties: "",
        },
        ManifestItem {
            id: TITLE_ID.to_owned(),
            href: TITLE_FILE.to_owned(),
            media_type: XHTML_MEDIA_TYPE,
            properties: "",
        },
    ];
    manifest.extend((0..chapter_count).map(|index| ManifestItem {
        id: chapter_id(index),
        href: chapter_file(index),
        media_type: XHTML_MEDIA_TYPE,
        properties: "",
    }));
    manifest.extend(
        images
            .iter()
            .enumerate()
            .map(|(index, image)| ManifestItem {
                id: format!("{IMAGE_PREFIX}{}", index + 1),
                href: image.href.clone(),
                media_type: PNG_MEDIA_TYPE,
                properties: "",
            }),
    );
    let manifest: Vec<String> = manifest
        .iter()
        .map(|item| {
            format!(
                "<item id=\"{}\" href=\"{}\" media-type=\"{}\"{}/>",
                item.id, item.href, item.media_type, item.properties
            )
        })
        .collect();
    let mut spine = vec![format!("<itemref idref=\"{TITLE_ID}\"/>")];
    spine.extend(
        (0..chapter_count).map(|index| format!("<itemref idref=\"{}\"/>", chapter_id(index))),
    );
    let creator = book
        .author
        .as_deref()
        .map(|author| format!("<dc:creator>{}</dc:creator>\n", escape(&prose(author))))
        .unwrap_or_default();
    let target = book.target_lang.as_str();
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"book-id\" xml:lang=\"{target}\">\n\
<metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n\
<dc:identifier id=\"book-id\">{IDENTIFIER_SCHEME}{identifier}</dc:identifier>\n\
<dc:title>{title}</dc:title>\n\
{creator}<dc:language>{target}</dc:language>\n\
<meta property=\"dcterms:modified\">{modified}</meta>\n\
</metadata>\n\
<manifest>\n{manifest}\n</manifest>\n\
<spine>\n{spine}\n</spine>\n\
</package>\n",
        identifier = identifier(book),
        title = escape(&prose(&book.title)),
        modified = iso_timestamp(modified),
        manifest = manifest.join(LINE_BREAK),
        spine = spine.join(LINE_BREAK),
    )
}

fn identifier(book: &BookIr) -> String {
    let mut hasher = ContentHasher::new();
    hasher.update(book.title.as_bytes());
    hasher.update(FIELD_SEPARATOR);
    hasher.update(book.author.as_deref().unwrap_or_default().as_bytes());
    hasher.update(FIELD_SEPARATOR);
    hasher.update(book.source_lang.as_str().as_bytes());
    hasher.update(FIELD_SEPARATOR);
    hasher.update(book.target_lang.as_str().as_bytes());
    for block in book.chapters.iter().flat_map(|chapter| &chapter.blocks) {
        hasher.update(FIELD_SEPARATOR);
        hasher.update(block.text.as_bytes());
    }
    hasher.finish().to_hex()
}

fn iso_timestamp(timestamp: Timestamp) -> String {
    let days = timestamp.0.div_euclid(SECONDS_PER_DAY);
    let seconds_of_day = timestamp.0.rem_euclid(SECONDS_PER_DAY);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        seconds_of_day / SECONDS_PER_HOUR,
        seconds_of_day % SECONDS_PER_HOUR / SECONDS_PER_MINUTE,
        seconds_of_day % SECONDS_PER_MINUTE
    )
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let shifted = days + EPOCH_SHIFT_DAYS;
    let era = shifted.div_euclid(DAYS_PER_ERA);
    let day_of_era = shifted.rem_euclid(DAYS_PER_ERA);
    let year_of_era = (day_of_era - day_of_era / DAYS_PER_LEAP_CYCLE
        + day_of_era / DAYS_PER_CENTURY
        - day_of_era / (DAYS_PER_ERA - 1))
        / DAYS_PER_YEAR;
    let day_of_year = day_of_era
        - (DAYS_PER_YEAR * year_of_era + year_of_era / YEARS_PER_LEAP_CYCLE
            - year_of_era / YEARS_PER_CENTURY);
    let month_index = (MONTH_SPAN_YEARS * day_of_year + MONTH_SPAN_OFFSET) / MONTH_SPAN_DAYS;
    let day =
        day_of_year - (MONTH_SPAN_DAYS * month_index + MONTH_SPAN_OFFSET) / MONTH_SPAN_YEARS + 1;
    let month = if month_index < MARCH_BASED_MONTHS_BEFORE_JANUARY {
        month_index + MARCH
    } else {
        month_index - MARCH_BASED_MONTHS_BEFORE_JANUARY + 1
    };
    let year = year_of_era + era * YEARS_PER_ERA + i64::from(month <= FEBRUARY);
    (year, month, day)
}
