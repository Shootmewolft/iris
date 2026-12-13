#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs::{self, File};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

use iris_domain::document::Rect;
use iris_domain::library::{DocumentPassword, RenderedPage};
use iris_domain::ports::{PageRenderer, SourceError};
use iris_store::image_cache::CachedRenderer;

const WIDTH: u32 = 800;
const PNG_BYTES: usize = 1000;
const ROOM_FOR_TWO_PAGES: u64 = 2100;
const CLOCK_AHEAD_SECS: u64 = 3600;

#[derive(Default)]
struct CountingRenderer {
    renders: AtomicUsize,
}

impl CountingRenderer {
    fn page(&self, section: u32) -> RenderedPage {
        self.renders.fetch_add(1, Ordering::SeqCst);
        let fill = u8::try_from(section).unwrap();
        RenderedPage {
            png: vec![fill; PNG_BYTES],
            width_px: WIDTH,
            height_px: WIDTH + section,
        }
    }

    fn count(&self) -> usize {
        self.renders.load(Ordering::SeqCst)
    }
}

impl PageRenderer for CountingRenderer {
    fn render_section(
        &self,
        _path: &Path,
        section: u32,
        _width_px: u32,
        _password: Option<&DocumentPassword>,
    ) -> Result<RenderedPage, SourceError> {
        Ok(self.page(section))
    }

    fn render_region(
        &self,
        _path: &Path,
        section: u32,
        _region: Rect,
        _width_px: u32,
        _password: Option<&DocumentPassword>,
    ) -> Result<RenderedPage, SourceError> {
        Ok(self.page(section))
    }

    fn embedded_image(
        &self,
        _path: &Path,
        section: u32,
        _figure: u32,
        _width_px: u32,
    ) -> Result<RenderedPage, SourceError> {
        Ok(self.page(section))
    }
}

struct Setup {
    inner: Arc<CountingRenderer>,
    cache: CachedRenderer,
    book: std::path::PathBuf,
    cache_dir: std::path::PathBuf,
    _root: tempfile::TempDir,
}

fn setup(limit: Option<u64>) -> Setup {
    let root = tempfile::tempdir().unwrap();
    let book = root.path().join("book.pdf");
    std::fs::write(&book, b"first edition").unwrap();
    let cache_dir = root.path().join("cache");
    let inner = Arc::new(CountingRenderer::default());
    let cache = CachedRenderer::new(inner.clone(), cache_dir.clone(), limit);
    Setup {
        inner,
        cache,
        book,
        cache_dir,
        _root: root,
    }
}

fn cached_bytes(dir: &Path) -> u64 {
    std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .map(|entry| entry.unwrap().metadata().unwrap().len())
                .sum()
        })
        .unwrap_or(0)
}

#[test]
fn a_page_rendered_twice_is_drawn_once_and_served_the_same() {
    let setup = setup(None);

    let first = setup
        .cache
        .render_section(&setup.book, 3, WIDTH, None)
        .unwrap();
    let second = setup
        .cache
        .render_section(&setup.book, 3, WIDTH, None)
        .unwrap();

    assert_eq!(first, second);
    assert_eq!(setup.inner.count(), 1);
}

#[test]
fn a_figure_is_cached_apart_from_its_page() {
    let setup = setup(None);
    let region = Rect {
        x: 1.0,
        y: 2.0,
        width: 3.0,
        height: 4.0,
    };

    setup
        .cache
        .render_section(&setup.book, 1, WIDTH, None)
        .unwrap();
    setup
        .cache
        .render_region(&setup.book, 1, region, WIDTH, None)
        .unwrap();
    setup
        .cache
        .render_region(&setup.book, 1, region, WIDTH, None)
        .unwrap();

    assert_eq!(setup.inner.count(), 2);
}

#[test]
fn a_changed_file_is_drawn_again() {
    let setup = setup(None);
    setup
        .cache
        .render_section(&setup.book, 0, WIDTH, None)
        .unwrap();

    std::fs::write(&setup.book, b"second, longer edition").unwrap();
    setup
        .cache
        .render_section(&setup.book, 0, WIDTH, None)
        .unwrap();

    assert_eq!(setup.inner.count(), 2);
}

#[test]
fn pages_of_a_protected_document_never_reach_the_disk() {
    let setup = setup(None);
    let password = DocumentPassword::new("secret".to_owned());

    setup
        .cache
        .render_section(&setup.book, 0, WIDTH, Some(&password))
        .unwrap();
    setup
        .cache
        .render_section(&setup.book, 0, WIDTH, Some(&password))
        .unwrap();

    assert_eq!(setup.inner.count(), 2);
    assert_eq!(cached_bytes(&setup.cache_dir), 0);
}

#[test]
fn the_least_recently_used_page_leaves_when_the_limit_is_reached() {
    let setup = setup(Some(ROOM_FOR_TWO_PAGES));
    setup
        .cache
        .render_section(&setup.book, 0, WIDTH, None)
        .unwrap();
    setup
        .cache
        .render_section(&setup.book, 1, WIDTH, None)
        .unwrap();
    setup
        .cache
        .render_section(&setup.book, 0, WIDTH, None)
        .unwrap();

    setup
        .cache
        .render_section(&setup.book, 2, WIDTH, None)
        .unwrap();

    assert!(cached_bytes(&setup.cache_dir) <= ROOM_FOR_TWO_PAGES);
    setup
        .cache
        .render_section(&setup.book, 0, WIDTH, None)
        .unwrap();
    assert_eq!(setup.inner.count(), 3);
    setup
        .cache
        .render_section(&setup.book, 1, WIDTH, None)
        .unwrap();
    assert_eq!(setup.inner.count(), 4);
}

#[test]
fn recency_holds_when_stored_pages_carry_the_same_future_time() {
    let setup = setup(Some(ROOM_FOR_TWO_PAGES));
    setup
        .cache
        .render_section(&setup.book, 0, WIDTH, None)
        .unwrap();
    setup
        .cache
        .render_section(&setup.book, 1, WIDTH, None)
        .unwrap();
    let ahead = SystemTime::now() + Duration::from_secs(CLOCK_AHEAD_SECS);
    for entry in fs::read_dir(&setup.cache_dir).unwrap() {
        let file = File::options()
            .write(true)
            .open(entry.unwrap().path())
            .unwrap();
        file.set_modified(ahead).unwrap();
    }
    let reopened = CachedRenderer::new(
        setup.inner.clone(),
        setup.cache_dir.clone(),
        Some(ROOM_FOR_TWO_PAGES),
    );

    reopened
        .render_section(&setup.book, 0, WIDTH, None)
        .unwrap();
    reopened
        .render_section(&setup.book, 2, WIDTH, None)
        .unwrap();
    reopened
        .render_section(&setup.book, 0, WIDTH, None)
        .unwrap();
    assert_eq!(setup.inner.count(), 3);
    reopened
        .render_section(&setup.book, 1, WIDTH, None)
        .unwrap();
    assert_eq!(setup.inner.count(), 4);
}

#[test]
fn a_lower_limit_applies_from_the_next_page() {
    let setup = setup(None);
    for section in 0..4 {
        setup
            .cache
            .render_section(&setup.book, section, WIDTH, None)
            .unwrap();
    }

    setup.cache.set_limit(Some(ROOM_FOR_TWO_PAGES));
    setup
        .cache
        .render_section(&setup.book, 4, WIDTH, None)
        .unwrap();

    assert!(cached_bytes(&setup.cache_dir) <= ROOM_FOR_TWO_PAGES);
}

#[test]
fn images_inside_a_book_come_straight_from_the_book() {
    let setup = setup(None);

    let image = setup
        .cache
        .embedded_image(&setup.book, 2, 0, WIDTH)
        .unwrap();

    assert_eq!(image.height_px, WIDTH + 2);
    assert_eq!(setup.inner.count(), 1);
}
