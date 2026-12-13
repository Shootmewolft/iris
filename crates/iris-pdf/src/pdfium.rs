use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use iris_domain::document::{ContentHasher, Rect};
use iris_domain::library::{
    DocumentFormat, DocumentInfo, DocumentPassword, ExtractedBlock, RenderedPage, SectionKind,
    clamp_render_width,
};
use iris_domain::ocr::PageSize;
use iris_domain::ports::{DocumentSource, PageRenderer, SourceError};
use pdfium_render::prelude::{
    PdfBitmap, PdfBitmapFormat, PdfDocument, PdfDocumentMetadataTagType, PdfFontWeight, PdfPage,
    PdfPageObject, PdfPageObjectCommon, PdfPageObjectType, PdfPageObjectsCommon, PdfPageTextChar,
    PdfPageXObjectFormObject, PdfRenderConfig, Pdfium, PdfiumError, PdfiumInternalError, Pixels,
};

use crate::EXTRACTOR_VERSION;
use crate::figures::embedded_graphic_kind;
use crate::fonts::{FontFlags, font_traits};
use crate::layout::{Bounds, Glyph, Graphic, GraphicKind, PageGlyphs};
use crate::pipeline::{PageProvider, extract_page};

pub const PDFIUM_DIR_ENV: &str = "IRIS_PDFIUM_DIR";

const HASH_CHUNK_BYTES: usize = 64 * 1024;
const PDFIUM_LINE_END_HYPHEN: char = '\u{2}';
const HYPHEN: char = '-';

static PDFIUM: OnceLock<Pdfium> = OnceLock::new();
static BINDING_GUARD: Mutex<()> = Mutex::new(());
static ACCESS_GUARD: Mutex<()> = Mutex::new(());

pub struct PdfiumSource {
    pdfium: &'static Pdfium,
}

impl PdfiumSource {
    pub fn new(library_dir: &Path) -> Result<Self, SourceError> {
        let directory = env_library_dir().unwrap_or_else(|| library_dir.to_path_buf());
        Self::bind(&directory)
    }

    pub fn from_env() -> Result<Self, SourceError> {
        let directory = env_library_dir().ok_or(SourceError::BackendUnavailable)?;
        Self::bind(&directory)
    }

    fn bind(directory: &Path) -> Result<Self, SourceError> {
        let _guard = BINDING_GUARD
            .lock()
            .map_err(|_| SourceError::BackendUnavailable)?;
        if let Some(pdfium) = PDFIUM.get() {
            return Ok(Self { pdfium });
        }
        let bindings =
            Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path(directory))
                .map_err(|_| SourceError::BackendUnavailable)?;
        Ok(Self {
            pdfium: PDFIUM.get_or_init(|| Pdfium::new(bindings)),
        })
    }

    fn open<'a>(
        &'a self,
        path: &Path,
        password: Option<&DocumentPassword>,
    ) -> Result<PdfDocument<'a>, SourceError> {
        if !path.is_file() {
            return Err(SourceError::NotFound);
        }
        self.pdfium
            .load_pdf_from_file(path, password.map(DocumentPassword::expose))
            .map_err(|error| match map_load_error(error) {
                SourceError::Encrypted if password.is_some() => SourceError::WrongPassword,
                other => other,
            })
    }
}

pub fn env_library_dir() -> Option<PathBuf> {
    std::env::var_os(PDFIUM_DIR_ENV)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn map_load_error(error: PdfiumError) -> SourceError {
    match error {
        PdfiumError::IoError(io) if io.kind() == ErrorKind::NotFound => SourceError::NotFound,
        PdfiumError::PdfiumLibraryInternalError(
            PdfiumInternalError::PasswordError | PdfiumInternalError::SecurityError,
        ) => SourceError::Encrypted,
        _ => SourceError::Unreadable,
    }
}

fn content_hash(path: &Path) -> Result<iris_domain::document::ContentHash, SourceError> {
    let mut file = File::open(path).map_err(|error| match error.kind() {
        ErrorKind::NotFound => SourceError::NotFound,
        _ => SourceError::Unreadable,
    })?;
    let mut hasher = ContentHasher::new();
    let mut buffer = vec![0_u8; HASH_CHUNK_BYTES];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|_| SourceError::Unreadable)?;
        if read == 0 {
            return Ok(hasher.finish());
        }
        hasher.update(&buffer[..read]);
    }
}

fn page_count(document: &PdfDocument<'_>) -> u32 {
    u32::try_from(document.pages().len()).unwrap_or(0)
}

fn is_heavy(weight: Option<PdfFontWeight>) -> bool {
    matches!(
        weight,
        Some(
            PdfFontWeight::Weight600
                | PdfFontWeight::Weight700Bold
                | PdfFontWeight::Weight800
                | PdfFontWeight::Weight900
        )
    )
}

fn read_glyph(character: &PdfPageTextChar<'_>, page_height: f32) -> Option<Glyph> {
    if character.is_generated().unwrap_or(true) {
        return None;
    }
    let ch = match character.unicode_char()? {
        PDFIUM_LINE_END_HYPHEN => HYPHEN,
        other => other,
    };
    if ch.is_whitespace() || ch.is_control() {
        return None;
    }
    let loose = character.loose_bounds().ok()?;
    let baseline = character.origin_y().ok()?.value;
    let flags = FontFlags {
        fixed_pitch: character.font_is_fixed_pitch(),
        italic: character.font_is_italic(),
        heavy_weight: is_heavy(character.font_weight()),
    };
    Some(Glyph {
        ch,
        bounds: Bounds {
            x0: loose.left().value,
            x1: loose.right().value,
            top: page_height - loose.top().value,
            bottom: page_height - loose.bottom().value,
        },
        baseline: page_height - baseline,
        size: character.scaled_font_size().value,
        font: font_traits(&character.font_name(), flags),
    })
}

fn form_kind(form: &PdfPageXObjectFormObject<'_>) -> Option<GraphicKind> {
    let (images, paths) =
        form.iter()
            .fold((0, 0), |(images, paths), child| match child.object_type() {
                PdfPageObjectType::Image => (images + 1, paths),
                PdfPageObjectType::Path => (images, paths + 1),
                _ => (images, paths),
            });
    embedded_graphic_kind(images, paths)
}

fn read_graphic(object: &PdfPageObject<'_>, page_height: f32) -> Option<Graphic> {
    let kind = match object.object_type() {
        PdfPageObjectType::Image => GraphicKind::Image,
        PdfPageObjectType::Path => GraphicKind::Path,
        PdfPageObjectType::XObjectForm => form_kind(object.as_x_object_form_object()?)?,
        _ => return None,
    };
    let rect = object.bounds().ok()?.to_rect();
    Some(Graphic {
        kind,
        bounds: Bounds {
            x0: rect.left().value,
            x1: rect.right().value,
            top: page_height - rect.top().value,
            bottom: page_height - rect.bottom().value,
        },
    })
}

fn read_page(document: &PdfDocument<'_>, index: u32) -> PageGlyphs {
    let Ok(page_index) = i32::try_from(index) else {
        return PageGlyphs::default();
    };
    let Ok(page) = document.pages().get(page_index) else {
        return PageGlyphs::default();
    };
    let width = page.width().value;
    let height = page.height().value;
    let glyphs = page
        .text()
        .map(|text| {
            text.chars()
                .iter()
                .filter_map(|character| read_glyph(&character, height))
                .collect()
        })
        .unwrap_or_default();
    let graphics = page
        .objects()
        .iter()
        .filter_map(|object| read_graphic(&object, height))
        .collect();
    PageGlyphs {
        width,
        height,
        glyphs,
        graphics,
    }
}

struct DocumentPages<'a, 'b> {
    document: &'b PdfDocument<'a>,
    count: u32,
}

impl PageProvider for DocumentPages<'_, '_> {
    fn page_count(&self) -> u32 {
        self.count
    }

    fn page(&mut self, index: u32) -> PageGlyphs {
        read_page(self.document, index)
    }
}

impl DocumentSource for PdfiumSource {
    fn extractor_version(&self) -> u32 {
        EXTRACTOR_VERSION
    }

    fn probe(
        &self,
        path: &Path,
        password: Option<&DocumentPassword>,
    ) -> Result<DocumentInfo, SourceError> {
        let content_hash = content_hash(path)?;
        let _access = ACCESS_GUARD
            .lock()
            .map_err(|_| SourceError::BackendUnavailable)?;
        let document = self.open(path, password)?;
        let title = document
            .metadata()
            .get(PdfDocumentMetadataTagType::Title)
            .map(|tag| tag.value().trim().to_string())
            .filter(|title| !title.is_empty());
        Ok(DocumentInfo {
            content_hash,
            format: DocumentFormat::Pdf,
            title,
            section_kind: SectionKind::Page,
            section_count: page_count(&document),
        })
    }

    fn extract_section(
        &self,
        path: &Path,
        section: u32,
        password: Option<&DocumentPassword>,
    ) -> Result<Vec<ExtractedBlock>, SourceError> {
        let _access = ACCESS_GUARD
            .lock()
            .map_err(|_| SourceError::BackendUnavailable)?;
        let document = self.open(path, password)?;
        let count = page_count(&document);
        if section >= count {
            return Err(SourceError::SectionOutOfRange);
        }
        let mut pages = DocumentPages {
            document: &document,
            count,
        };
        Ok(extract_page(&mut pages, section))
    }
}

impl PdfiumSource {
    fn with_page<T>(
        &self,
        path: &Path,
        section: u32,
        password: Option<&DocumentPassword>,
        render: impl FnOnce(&PdfPage<'_>) -> Result<T, SourceError>,
    ) -> Result<T, SourceError> {
        let _access = ACCESS_GUARD
            .lock()
            .map_err(|_| SourceError::BackendUnavailable)?;
        let document = self.open(path, password)?;
        if section >= page_count(&document) {
            return Err(SourceError::SectionOutOfRange);
        }
        let page_index = i32::try_from(section).map_err(|_| SourceError::SectionOutOfRange)?;
        let page = document
            .pages()
            .get(page_index)
            .map_err(|_| SourceError::SectionOutOfRange)?;
        render(&page)
    }
}

impl PageRenderer for PdfiumSource {
    fn render_section(
        &self,
        path: &Path,
        section: u32,
        width_px: u32,
        password: Option<&DocumentPassword>,
    ) -> Result<RenderedPage, SourceError> {
        let target_width =
            Pixels::try_from(clamp_render_width(width_px)).map_err(|_| SourceError::Unreadable)?;
        self.with_page(path, section, password, |page| {
            let config = PdfRenderConfig::new().set_target_width(target_width);
            let bitmap = page
                .render_with_config(&config)
                .map_err(|_| SourceError::Unreadable)?;
            encode_png(&bitmap)
        })
    }

    fn page_size(
        &self,
        path: &Path,
        section: u32,
        password: Option<&DocumentPassword>,
    ) -> Result<PageSize, SourceError> {
        self.with_page(path, section, password, |page| {
            Ok(PageSize {
                width_pt: page.width().value,
                height_pt: page.height().value,
            })
        })
    }

    fn render_region(
        &self,
        path: &Path,
        section: u32,
        region: Rect,
        width_px: u32,
        password: Option<&DocumentPassword>,
    ) -> Result<RenderedPage, SourceError> {
        let target_width = clamp_render_width(width_px);
        self.with_page(path, section, password, |page| {
            let crop = region_crop(
                region,
                page.width().value,
                page.height().value,
                target_width,
            )
            .ok_or(SourceError::SectionOutOfRange)?;
            let mut bitmap = PdfBitmap::empty(crop.width, crop.height, PdfBitmapFormat::default())
                .map_err(|_| SourceError::Unreadable)?;
            let config = PdfRenderConfig::new()
                .set_fixed_size(crop.page_width, crop.page_height)
                .set_origin(-crop.left, -crop.top);
            page.render_into_bitmap_with_config(&mut bitmap, &config)
                .map_err(|_| SourceError::Unreadable)?;
            encode_png(&bitmap)
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RegionCrop {
    page_width: Pixels,
    page_height: Pixels,
    left: Pixels,
    top: Pixels,
    width: Pixels,
    height: Pixels,
}

fn region_crop(
    region: Rect,
    page_width: f32,
    page_height: f32,
    target_width: u32,
) -> Option<RegionCrop> {
    let left = region.x.max(0.0);
    let top = region.y.max(0.0);
    let right = (region.x + region.width).min(page_width);
    let bottom = (region.y + region.height).min(page_height);
    if right <= left || bottom <= top {
        return None;
    }
    let scale = target_width as f32 / (right - left);
    let to_pixels = |value: f32| -> Option<Pixels> {
        let rounded = (value * scale).round();
        (rounded.is_finite() && rounded >= 0.0 && rounded <= Pixels::MAX as f32)
            .then_some(rounded as Pixels)
    };
    let left_px = to_pixels(left)?;
    let top_px = to_pixels(top)?;
    Some(RegionCrop {
        page_width: to_pixels(page_width)?,
        page_height: to_pixels(page_height)?,
        left: left_px,
        top: top_px,
        width: Pixels::try_from(target_width).ok()?,
        height: to_pixels(bottom)?.saturating_sub(top_px).max(1),
    })
}

fn encode_png(bitmap: &PdfBitmap<'_>) -> Result<RenderedPage, SourceError> {
    let width_px = u32::try_from(bitmap.width()).map_err(|_| SourceError::Unreadable)?;
    let height_px = u32::try_from(bitmap.height()).map_err(|_| SourceError::Unreadable)?;
    let mut png_bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut png_bytes, width_px, height_px);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder
        .write_header()
        .map_err(|_| SourceError::Unreadable)?;
    writer
        .write_image_data(&bitmap.as_rgba_bytes())
        .map_err(|_| SourceError::Unreadable)?;
    writer.finish().map_err(|_| SourceError::Unreadable)?;
    Ok(RenderedPage {
        png: png_bytes,
        width_px,
        height_px,
    })
}
