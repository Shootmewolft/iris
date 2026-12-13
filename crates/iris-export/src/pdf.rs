use std::collections::HashMap;
use std::sync::LazyLock;

use iris_domain::book::{BookBlock, BookChapter, BookIr, ExportImage, ExportLayout};
use iris_domain::document::BlockKind;
use iris_domain::language::LanguageCode;
use iris_domain::ports::ExportError;
use iris_domain::table::TableGrid;
use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::layout::{Frame, FrameItem};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_layout::PagedDocument;
use typst_pdf::PdfOptions;

use crate::content::{
    Item, column_count, is_allowed_char, is_note, is_verbatim, items, original_of, padded_row,
    prose, shown_original, table, validate_images, verbatim,
};

const MAIN_PATH: &str = "/main.typ";
const IMAGE_PATH_PREFIX: &str = "/images/image-";
const IMAGE_PATH_SUFFIX: &str = ".png";
const BODY_FONT: &str = "Libertinus Serif";
const MONO_FONT: &str = "DejaVu Sans Mono";
const POINTS_PER_PIXEL: f64 = 0.75;
const MAX_IMAGE_WIDTH_PT: f64 = 450.0;
const MAX_CACHE_AGE: usize = 0;
const BLOCK_SEPARATOR: &str = "\n\n";
const TEXT_SEPARATOR: &str = " ";
const PREAMBLE: &str = "#set page(paper: \"a4\", margin: 2.5cm, numbering: \"1\")\n\
#set par(spacing: 1.1em)\n\
#show raw: set text(size: 0.9em)\n\
#show heading.where(level: 1): set block(below: 1.2em)\n";

pub struct TypesetPreview {
    pub page_count: usize,
    pub pages: Vec<String>,
    pub image_count: usize,
}

pub fn render(book: &BookIr, layout: ExportLayout) -> Result<Vec<u8>, ExportError> {
    let document = compile(book, layout)?;
    typst_pdf::pdf(&document, &PdfOptions::default()).map_err(|_| ExportError::Typeset)
}

pub fn typeset(book: &BookIr, layout: ExportLayout) -> Result<TypesetPreview, ExportError> {
    let document = compile(book, layout)?;
    let pages: Vec<String> = document
        .pages()
        .iter()
        .map(|page| {
            let mut runs = Vec::new();
            collect_text(&page.frame, &mut runs);
            runs.join(TEXT_SEPARATOR)
        })
        .collect();
    let image_count = document
        .pages()
        .iter()
        .map(|page| count_images(&page.frame))
        .sum();
    Ok(TypesetPreview {
        page_count: pages.len(),
        pages,
        image_count,
    })
}

fn compile(book: &BookIr, layout: ExportLayout) -> Result<PagedDocument, ExportError> {
    validate_images(book)?;
    let mut writer = SourceWriter {
        layout,
        source_lang: &book.source_lang,
        images: Vec::new(),
    };
    let source = writer.document(book);
    let world = BookWorld::new(source, writer.images)?;
    let result = typst::compile::<PagedDocument>(&world).output;
    typst::comemo::evict(MAX_CACHE_AGE);
    result.map_err(|_| ExportError::Typeset)
}

fn collect_text(frame: &Frame, runs: &mut Vec<String>) {
    for (_, item) in frame.items() {
        match item {
            FrameItem::Group(group) => collect_text(&group.frame, runs),
            FrameItem::Text(text) => runs.push(text.text.to_string()),
            _ => {}
        }
    }
}

fn count_images(frame: &Frame) -> usize {
    frame
        .items()
        .map(|(_, item)| match item {
            FrameItem::Group(group) => count_images(&group.frame),
            FrameItem::Image(..) => 1,
            _ => 0,
        })
        .sum()
}

struct SourceWriter<'a> {
    layout: ExportLayout,
    source_lang: &'a LanguageCode,
    images: Vec<(String, Vec<u8>)>,
}

impl SourceWriter<'_> {
    fn document(&mut self, book: &BookIr) -> String {
        let author = book
            .author
            .as_deref()
            .map(|author| format!(", author: ({},)", literal(&prose(author))))
            .unwrap_or_default();
        let mut blocks = vec![
            format!(
                "{PREAMBLE}#set document(title: {}{author}, date: none)\n\
#set text(font: ({}, {}), lang: {}, size: 11pt)",
                literal(&prose(&book.title)),
                literal(BODY_FONT),
                literal(MONO_FONT),
                literal(book.target_lang.as_str()),
            ),
            self.title_page(book),
        ];
        for chapter in &book.chapters {
            blocks.extend(self.chapter(chapter));
        }
        blocks.join(BLOCK_SEPARATOR)
    }

    fn title_page(&self, book: &BookIr) -> String {
        let author = book
            .author
            .as_deref()
            .map(|author| format!(", text(style: \"italic\", {})", literal(&prose(author))))
            .unwrap_or_default();
        format!(
            "#align(center + horizon, stack(spacing: 1.5em, text(size: 2em, weight: \"bold\", {}){author}))",
            literal(&prose(&book.title))
        )
    }

    fn chapter(&mut self, chapter: &BookChapter) -> Vec<String> {
        let mut blocks = vec!["#pagebreak(weak: true)".to_owned()];
        if let Some(title) = &chapter.title {
            blocks.push(format!(
                "#heading(level: 1, {})",
                literal(&prose(&title.text))
            ));
            blocks.extend(
                self.original_paragraph(shown_original(title.distinct_original(), self.layout)),
            );
        }
        for item in items(&chapter.blocks) {
            match item {
                Item::List(list) => blocks.push(self.list(&list)),
                Item::Single(block) => blocks.extend(self.block(block)),
            }
        }
        blocks
    }

    fn list(&self, list: &[&BookBlock]) -> String {
        let entries: Vec<String> = list
            .iter()
            .map(|block| {
                let original = original_of(block, self.layout)
                    .map(|original| format!("#linebreak()#{}", self.original_text_call(original)))
                    .unwrap_or_default();
                format!("[#text({}){original}]", literal(&prose(&block.text)))
            })
            .collect();
        format!("#list({})", entries.join(", "))
    }

    fn block(&mut self, block: &BookBlock) -> Vec<String> {
        let original = original_of(block, self.layout);
        let text = literal(&prose(&block.text));
        match block.kind {
            BlockKind::Table => return self.table_block(block, original),
            kind if is_verbatim(kind) => {
                let mut blocks = vec![format!("#{}", raw_call(&block.text))];
                blocks.extend(
                    original
                        .map(|original| format!("#{}", self.original_call(&raw_call(original)))),
                );
                return blocks;
            }
            _ => {}
        }
        let mut blocks = Vec::new();
        match (block.kind, &block.image) {
            (_, Some(image)) => blocks.push(self.figure(&block.text, image)),
            (_, None) if prose(&block.text).is_empty() => {}
            (BlockKind::Heading, None) => blocks.push(format!("#heading(level: 2, {text})")),
            (BlockKind::Quote, None) => blocks.push(format!("#quote(block: true, {text})")),
            (kind, None) if is_note(kind) => {
                blocks.push(format!("#text(size: 0.9em, {text})"));
            }
            (_, None) if block.untranslated => {
                blocks.push(format!("#{}", self.original_text_call(&block.text)));
            }
            (_, None) => blocks.push(format!("#text({text})")),
        }
        blocks.extend(self.original_paragraph(original));
        blocks
    }

    fn figure(&mut self, caption: &str, image: &ExportImage) -> String {
        let path = format!(
            "{IMAGE_PATH_PREFIX}{}{IMAGE_PATH_SUFFIX}",
            self.images.len() + 1
        );
        self.images.push((path.clone(), image.png.clone()));
        let width = (f64::from(image.width_px) * POINTS_PER_PIXEL).min(MAX_IMAGE_WIDTH_PT);
        let caption = prose(caption);
        let caption = if caption.is_empty() {
            String::new()
        } else {
            format!(", caption: text({})", literal(&caption))
        };
        format!(
            "#figure(image({}, format: \"png\", width: {width:.2}pt), numbering: none{caption})",
            literal(&path)
        )
    }

    fn table_block(&self, block: &BookBlock, original: Option<&str>) -> Vec<String> {
        let Some(grid) = table(&block.text) else {
            let mut blocks = vec![format!("#text({})", literal(&prose(&block.text)))];
            blocks.extend(self.original_paragraph(original));
            return blocks;
        };
        let mut blocks = vec![format!("#{}", table_call(&grid))];
        if let Some(original) = original {
            match table(original) {
                Some(original_grid) => {
                    blocks.push(format!(
                        "#{}",
                        self.original_call(&table_call(&original_grid))
                    ));
                }
                None => blocks.extend(self.original_paragraph(Some(original))),
            }
        }
        blocks
    }

    fn original_paragraph(&self, original: Option<&str>) -> Option<String> {
        original.map(|original| format!("#{}", self.original_text_call(original)))
    }

    fn original_text_call(&self, original: &str) -> String {
        self.original_call(&literal(&prose(original)))
    }

    fn original_call(&self, body: &str) -> String {
        format!(
            "text(lang: {}, style: \"italic\", fill: luma(35%), {body})",
            literal(self.source_lang.as_str())
        )
    }
}

fn raw_call(text: &str) -> String {
    format!("raw(block: true, {})", literal(verbatim(text)))
}

fn table_call(grid: &TableGrid) -> String {
    let columns = column_count(grid);
    let header_rows = grid.header_rows.min(grid.rows.len());
    let cells = |rows: &[Vec<iris_domain::table::TableCell>]| -> Vec<String> {
        rows.iter()
            .flat_map(|row| padded_row(row, columns))
            .map(|cell| literal(&prose(cell)))
            .collect()
    };
    let mut arguments = vec![format!("columns: {columns}")];
    if header_rows > 0 {
        arguments.push(format!(
            "table.header({})",
            cells(&grid.rows[..header_rows]).join(", ")
        ));
    }
    arguments.extend(cells(&grid.rows[header_rows..]));
    format!("table({})", arguments.join(", "))
}

fn literal(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len() + 2);
    escaped.push('"');
    for ch in text.chars().filter(|ch| is_allowed_char(*ch)) {
        match ch {
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            '\n' => escaped.push_str("\\n"),
            '\t' => escaped.push_str("\\t"),
            _ => escaped.push(ch),
        }
    }
    escaped.push('"');
    escaped
}

static FONTS: LazyLock<Vec<Font>> = LazyLock::new(|| {
    typst_assets::fonts()
        .flat_map(|data| Font::iter(Bytes::new(data)))
        .filter(|font| {
            let family = font.info().family.as_str();
            family == BODY_FONT || family == MONO_FONT
        })
        .collect()
});

struct BookWorld {
    library: LazyHash<Library>,
    book: LazyHash<FontBook>,
    main: Source,
    files: HashMap<FileId, Bytes>,
}

impl BookWorld {
    fn new(source: String, images: Vec<(String, Vec<u8>)>) -> Result<Self, ExportError> {
        let main = file_id(MAIN_PATH)?;
        let mut files = HashMap::with_capacity(images.len());
        for (path, png) in images {
            files.insert(file_id(&path)?, Bytes::new(png));
        }
        Ok(Self {
            library: LazyHash::new(Library::default()),
            book: LazyHash::new(FontBook::from_fonts(FONTS.iter())),
            main: Source::new(main, source),
            files,
        })
    }
}

fn file_id(path: &str) -> Result<FileId, ExportError> {
    let path = VirtualPath::new(path).map_err(|_| ExportError::Typeset)?;
    Ok(RootedPath::new(VirtualRoot::Project, path).intern())
}

impl World for BookWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &self.book
    }

    fn main(&self) -> FileId {
        self.main.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() {
            Ok(self.main.clone())
        } else {
            Err(FileError::AccessDenied)
        }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.files.get(&id).cloned().ok_or(FileError::AccessDenied)
    }

    fn font(&self, index: usize) -> Option<Font> {
        FONTS.get(index).cloned()
    }

    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        None
    }
}
