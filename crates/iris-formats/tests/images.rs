#![allow(clippy::expect_used)]

use std::path::{Path, PathBuf};

use iris_domain::ports::{PageRenderer, SourceError};
use iris_formats::FormatSource;

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];
const TITLE_PAGE_SECTION: u32 = 0;
const FIRST_FIGURE: u32 = 0;
const MISSING_FIGURE: u32 = 7;
const REQUESTED_WIDTH: u32 = 300;

fn sample_book() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../apps/desktop/src-tauri/resources/samples/the-strange-case-of-dr-jekyll-and-mr-hyde.epub")
}

#[test]
fn epub_figure_is_drawn_from_the_image_inside_the_book() {
    let page = FormatSource::new()
        .embedded_image(
            &sample_book(),
            TITLE_PAGE_SECTION,
            FIRST_FIGURE,
            REQUESTED_WIDTH,
        )
        .expect("title page image");

    assert!(page.png.starts_with(&PNG_SIGNATURE));
    assert!(page.width_px > 0 && page.width_px <= REQUESTED_WIDTH);
    assert!(page.height_px > 0);
}

#[test]
fn epub_figure_past_the_last_image_is_out_of_range() {
    let missing = FormatSource::new().embedded_image(
        &sample_book(),
        TITLE_PAGE_SECTION,
        MISSING_FIGURE,
        REQUESTED_WIDTH,
    );

    assert!(matches!(missing, Err(SourceError::SectionOutOfRange)));
}
