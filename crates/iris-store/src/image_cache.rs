use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use iris_domain::document::{Rect, TextHash};
use iris_domain::library::{DocumentPassword, RenderedPage};
use iris_domain::ocr::PageSize;
use iris_domain::ports::{PageRenderer, SourceError};

const UNLIMITED: u64 = u64::MAX;
const HEADER_LEN: usize = 8;
const ENTRY_EXTENSION: &str = "page";
const PARTIAL_EXTENSION: &str = "partial";

enum Drawing {
    Page,
    Region(Rect),
}

pub struct CachedRenderer {
    inner: Arc<dyn PageRenderer>,
    dir: PathBuf,
    limit: AtomicU64,
    eviction: Mutex<()>,
}

impl CachedRenderer {
    pub fn new(inner: Arc<dyn PageRenderer>, dir: PathBuf, limit: Option<u64>) -> Self {
        Self {
            inner,
            dir,
            limit: AtomicU64::new(limit.unwrap_or(UNLIMITED)),
            eviction: Mutex::new(()),
        }
    }

    pub fn set_limit(&self, limit: Option<u64>) {
        self.limit
            .store(limit.unwrap_or(UNLIMITED), Ordering::SeqCst);
    }

    fn cached(
        &self,
        path: &Path,
        section: u32,
        width_px: u32,
        drawing: Drawing,
        password: Option<&DocumentPassword>,
        draw: impl FnOnce() -> Result<RenderedPage, SourceError>,
    ) -> Result<RenderedPage, SourceError> {
        let entry = match password {
            None => entry_name(path, section, width_px, &drawing).map(|name| self.dir.join(name)),
            Some(_) => None,
        };
        let Some(entry) = entry else {
            return draw();
        };
        if let Some(page) = read_entry(&entry) {
            return Ok(page);
        }
        let page = draw()?;
        if write_entry(&self.dir, &entry, &page).is_ok() {
            self.evict();
        }
        Ok(page)
    }

    fn evict(&self) {
        let limit = self.limit.load(Ordering::SeqCst);
        if limit == UNLIMITED {
            return;
        }
        let Ok(_guard) = self.eviction.lock() else {
            return;
        };
        let Ok(listing) = fs::read_dir(&self.dir) else {
            return;
        };
        let mut entries: Vec<(SystemTime, u64, PathBuf)> = listing
            .filter_map(Result::ok)
            .filter(|entry| {
                entry
                    .path()
                    .extension()
                    .is_some_and(|ext| ext == ENTRY_EXTENSION)
            })
            .filter_map(|entry| {
                let metadata = entry.metadata().ok()?;
                Some((metadata.modified().ok()?, metadata.len(), entry.path()))
            })
            .collect();
        let mut total: u64 = entries.iter().map(|(_, len, _)| len).sum();
        entries.sort_by_key(|(modified, _, _)| *modified);
        for (_, len, path) in entries {
            if total <= limit {
                break;
            }
            if fs::remove_file(&path).is_ok() {
                total = total.saturating_sub(len);
            }
        }
    }
}

fn entry_name(path: &Path, section: u32, width_px: u32, drawing: &Drawing) -> Option<String> {
    let metadata = fs::metadata(path).ok()?;
    let modified = metadata
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_nanos();
    let shape = match drawing {
        Drawing::Page => String::new(),
        Drawing::Region(region) => format!(
            "{}:{}:{}:{}",
            region.x.to_bits(),
            region.y.to_bits(),
            region.width.to_bits(),
            region.height.to_bits()
        ),
    };
    let key = format!(
        "{}|{}|{modified}|{section}|{width_px}|{shape}",
        path.to_string_lossy(),
        metadata.len()
    );
    Some(format!("{}.{ENTRY_EXTENSION}", TextHash::of(&key).to_hex()))
}

fn read_entry(entry: &Path) -> Option<RenderedPage> {
    let bytes = fs::read(entry).ok()?;
    let (header, png) = bytes.split_at_checked(HEADER_LEN)?;
    let (width, height) = header.split_at(HEADER_LEN / 2);
    let page = RenderedPage {
        png: png.to_vec(),
        width_px: u32::from_le_bytes(width.try_into().ok()?),
        height_px: u32::from_le_bytes(height.try_into().ok()?),
    };
    if let Ok(file) = File::options().write(true).open(entry) {
        let _ = file.set_modified(SystemTime::now());
    }
    Some(page)
}

fn write_entry(dir: &Path, entry: &Path, page: &RenderedPage) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let partial = entry.with_extension(PARTIAL_EXTENSION);
    let mut file = File::create(&partial)?;
    file.write_all(&page.width_px.to_le_bytes())?;
    file.write_all(&page.height_px.to_le_bytes())?;
    file.write_all(&page.png)?;
    file.sync_all()?;
    fs::rename(&partial, entry)
}

impl PageRenderer for CachedRenderer {
    fn render_section(
        &self,
        path: &Path,
        section: u32,
        width_px: u32,
        password: Option<&DocumentPassword>,
    ) -> Result<RenderedPage, SourceError> {
        self.cached(path, section, width_px, Drawing::Page, password, || {
            self.inner.render_section(path, section, width_px, password)
        })
    }

    fn page_size(
        &self,
        path: &Path,
        section: u32,
        password: Option<&DocumentPassword>,
    ) -> Result<PageSize, SourceError> {
        self.inner.page_size(path, section, password)
    }

    fn render_region(
        &self,
        path: &Path,
        section: u32,
        region: Rect,
        width_px: u32,
        password: Option<&DocumentPassword>,
    ) -> Result<RenderedPage, SourceError> {
        self.cached(
            path,
            section,
            width_px,
            Drawing::Region(region),
            password,
            || {
                self.inner
                    .render_region(path, section, region, width_px, password)
            },
        )
    }

    fn embedded_image(
        &self,
        path: &Path,
        section: u32,
        figure: u32,
        width_px: u32,
    ) -> Result<RenderedPage, SourceError> {
        self.inner.embedded_image(path, section, figure, width_px)
    }
}
