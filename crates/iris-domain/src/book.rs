use crate::document::BlockKind;
use crate::language::LanguageCode;

const MARKDOWN_EXTENSION: &str = "md";
const HTML_EXTENSION: &str = "html";
const EPUB_EXTENSION: &str = "epub";
const PDF_EXTENSION: &str = "pdf";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExportFormat {
    Markdown,
    Html,
    Epub,
    Pdf,
}

impl ExportFormat {
    pub fn extension(self) -> &'static str {
        match self {
            ExportFormat::Markdown => MARKDOWN_EXTENSION,
            ExportFormat::Html => HTML_EXTENSION,
            ExportFormat::Epub => EPUB_EXTENSION,
            ExportFormat::Pdf => PDF_EXTENSION,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExportLayout {
    TranslationOnly,
    Bilingual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExportRange {
    WholeBook,
    Sections { first: u32, last: u32 },
}

impl ExportRange {
    pub fn sections(self, section_count: u32) -> Option<std::ops::Range<u32>> {
        match self {
            ExportRange::WholeBook => Some(0..section_count),
            ExportRange::Sections { first, last } => {
                (first <= last && last < section_count).then_some(first..last + 1)
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MissingTranslation {
    KeepOriginalMarked,
    Omit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExportOptions {
    pub format: ExportFormat,
    pub layout: ExportLayout,
    pub range: ExportRange,
    pub include_notes: bool,
    pub missing: MissingTranslation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportImage {
    pub png: Vec<u8>,
    pub width_px: u32,
    pub height_px: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookBlock {
    pub kind: BlockKind,
    pub text: String,
    pub original: Option<String>,
    pub image: Option<ExportImage>,
    pub untranslated: bool,
}

impl BookBlock {
    pub fn new(kind: BlockKind, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
            original: None,
            image: None,
            untranslated: false,
        }
    }

    pub fn marked_untranslated(mut self) -> Self {
        self.untranslated = true;
        self
    }

    pub fn with_original(mut self, original: impl Into<String>) -> Self {
        self.original = Some(original.into());
        self
    }

    pub fn with_image(mut self, image: ExportImage) -> Self {
        self.image = Some(image);
        self
    }

    pub fn distinct_original(&self) -> Option<&str> {
        distinct_original(&self.text, self.original.as_deref())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookHeading {
    pub text: String,
    pub original: Option<String>,
}

impl BookHeading {
    pub fn distinct_original(&self) -> Option<&str> {
        distinct_original(&self.text, self.original.as_deref())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookChapter {
    pub title: Option<BookHeading>,
    pub blocks: Vec<BookBlock>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookIr {
    pub title: String,
    pub author: Option<String>,
    pub source_lang: LanguageCode,
    pub target_lang: LanguageCode,
    pub chapters: Vec<BookChapter>,
}

pub fn chapters_from_blocks(blocks: Vec<BookBlock>) -> Vec<BookChapter> {
    let mut chapters: Vec<BookChapter> = Vec::new();
    for block in blocks {
        let is_heading = block.kind == BlockKind::Heading;
        match chapters.last_mut() {
            Some(current) if is_heading && current.blocks.is_empty() && current.title.is_none() => {
                current.title = Some(heading_of(block));
            }
            Some(current) if !is_heading || current.blocks.is_empty() => {
                current.blocks.push(block);
            }
            _ if is_heading => chapters.push(BookChapter {
                title: Some(heading_of(block)),
                blocks: Vec::new(),
            }),
            _ => chapters.push(BookChapter {
                title: None,
                blocks: vec![block],
            }),
        }
    }
    chapters
}

fn heading_of(block: BookBlock) -> BookHeading {
    BookHeading {
        text: block.text,
        original: block.original,
    }
}

fn distinct_original<'a>(text: &str, original: Option<&'a str>) -> Option<&'a str> {
    let original = original?.trim();
    let differs = !original.is_empty() && original != text.trim();
    differs.then_some(original)
}
