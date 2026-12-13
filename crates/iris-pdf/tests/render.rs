#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::path::PathBuf;
use std::time::Instant;

use iris_domain::document::Rect;
use iris_domain::library::{DocumentPassword, MIN_RENDER_WIDTH_PX, RenderedPage};
use iris_domain::ports::{PageRenderer, SourceError};

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];
const TARGET_WIDTH_PX: u32 = 800;
const TOO_NARROW_WIDTH_PX: u32 = 10;
const PROSE_PAGE_WIDTH_IN: f64 = 5.5;
const PROSE_PAGE_HEIGHT_IN: f64 = 8.5;
const HEIGHT_TOLERANCE_PX: f64 = 1.0;
const FIXTURE_PAGES: u32 = 3;
const LOCKED_PASSWORD: &str = "iris-fixture";
const MISSING_FIXTURE: &str = "does-not-exist.pdf";
const PROSE_PAGE_WIDTH_PT: f32 = 396.0;
const FULL_PAGE_SCALE: u32 = 2;
const MAX_MEAN_CHANNEL_DIFF: f64 = 2.0;
const RGBA_CHANNELS: usize = 4;
const TEXT_REGION: Rect = Rect {
    x: 36.0,
    y: 72.0,
    width: 200.0,
    height: 150.0,
};
const OFF_PAGE_REGION: Rect = Rect {
    x: 1000.0,
    y: 1000.0,
    width: 50.0,
    height: 50.0,
};

fn locked_pdf() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/encrypted/prose-locked.pdf")
}

fn expected_height(width_px: u32) -> f64 {
    f64::from(width_px) * PROSE_PAGE_HEIGHT_IN / PROSE_PAGE_WIDTH_IN
}

fn decoded(page: &RenderedPage) -> (u32, u32, Vec<u8>) {
    let decoder = png::Decoder::new(std::io::Cursor::new(page.png.as_slice()));
    let mut reader = decoder.read_info().unwrap();
    let mut buffer = vec![0_u8; reader.output_buffer_size().unwrap()];
    let frame = reader.next_frame(&mut buffer).unwrap();
    buffer.truncate(frame.buffer_size());
    (frame.width, frame.height, buffer)
}

fn decoded_size(page: &RenderedPage) -> (u32, u32) {
    let (width, height, _) = decoded(page);
    (width, height)
}

fn crop(pixels: &[u8], stride_px: u32, x: u32, y: u32, width: u32, height: u32) -> Vec<u8> {
    let stride = stride_px as usize * RGBA_CHANNELS;
    (y..y + height)
        .flat_map(|row| {
            let start = row as usize * stride + x as usize * RGBA_CHANNELS;
            pixels[start..start + width as usize * RGBA_CHANNELS].to_vec()
        })
        .collect()
}

fn mean_channel_diff(a: &[u8], b: &[u8]) -> f64 {
    assert_eq!(a.len(), b.len());
    let total: u64 = a
        .iter()
        .zip(b)
        .map(|(left, right)| u64::from(left.abs_diff(*right)))
        .sum();
    total as f64 / a.len() as f64
}

#[test]
fn first_page_renders_as_png_at_requested_width_keeping_aspect_ratio() {
    let Some(source) = common::source() else {
        return;
    };
    let started = Instant::now();
    let page = source
        .render_section(&common::phase0_pdf("prose"), 0, TARGET_WIDTH_PX, None)
        .unwrap();
    eprintln!("render at {TARGET_WIDTH_PX}px took {:?}", started.elapsed());
    assert!(page.png.starts_with(&PNG_SIGNATURE));
    assert_eq!(page.width_px, TARGET_WIDTH_PX);
    assert!(
        (f64::from(page.height_px) - expected_height(TARGET_WIDTH_PX)).abs() <= HEIGHT_TOLERANCE_PX
    );
    assert_eq!(decoded_size(&page), (page.width_px, page.height_px));
}

#[test]
fn requested_width_is_clamped_to_the_domain_bounds() {
    let Some(source) = common::source() else {
        return;
    };
    let page = source
        .render_section(&common::phase0_pdf("prose"), 0, TOO_NARROW_WIDTH_PX, None)
        .unwrap();
    assert_eq!(page.width_px, MIN_RENDER_WIDTH_PX);
    assert_eq!(decoded_size(&page), (page.width_px, page.height_px));
}

#[test]
fn page_past_the_last_one_is_out_of_range() {
    let Some(source) = common::source() else {
        return;
    };
    assert_eq!(
        source.render_section(
            &common::phase0_pdf("prose"),
            FIXTURE_PAGES,
            TARGET_WIDTH_PX,
            None
        ),
        Err(SourceError::SectionOutOfRange)
    );
}

#[test]
fn missing_file_is_not_found() {
    let Some(source) = common::source() else {
        return;
    };
    assert_eq!(
        source.render_section(
            &common::crate_fixture(MISSING_FIXTURE),
            0,
            TARGET_WIDTH_PX,
            None
        ),
        Err(SourceError::NotFound)
    );
}

#[test]
fn encrypted_pdf_needs_its_password_to_render() {
    let Some(source) = common::source() else {
        return;
    };
    assert_eq!(
        source.render_section(&locked_pdf(), 0, TARGET_WIDTH_PX, None),
        Err(SourceError::Encrypted)
    );
    let password = DocumentPassword::new(LOCKED_PASSWORD.to_owned());
    let page = source
        .render_section(&locked_pdf(), 0, TARGET_WIDTH_PX, Some(&password))
        .unwrap();
    assert!(page.png.starts_with(&PNG_SIGNATURE));
    assert_eq!(page.width_px, TARGET_WIDTH_PX);
}

#[test]
fn rendering_is_deterministic() {
    let Some(source) = common::source() else {
        return;
    };
    let path = common::phase0_pdf("prose");
    assert_eq!(
        source.render_section(&path, 0, TARGET_WIDTH_PX, None),
        source.render_section(&path, 0, TARGET_WIDTH_PX, None)
    );
}

#[test]
fn region_renders_at_requested_width_keeping_the_region_aspect_ratio() {
    let Some(source) = common::source() else {
        return;
    };
    let region = source
        .render_region(
            &common::phase0_pdf("prose"),
            0,
            TEXT_REGION,
            TARGET_WIDTH_PX,
            None,
        )
        .unwrap();
    assert!(region.png.starts_with(&PNG_SIGNATURE));
    assert_eq!(region.width_px, TARGET_WIDTH_PX);
    let expected =
        f64::from(TARGET_WIDTH_PX) * f64::from(TEXT_REGION.height) / f64::from(TEXT_REGION.width);
    assert!((f64::from(region.height_px) - expected).abs() <= HEIGHT_TOLERANCE_PX);
    assert_eq!(decoded_size(&region), (region.width_px, region.height_px));
}

#[test]
fn region_shows_the_same_pixels_as_that_area_of_the_full_page() {
    let Some(source) = common::source() else {
        return;
    };
    let path = common::phase0_pdf("prose");
    let page_width_px = PROSE_PAGE_WIDTH_PT as u32 * FULL_PAGE_SCALE;
    let region_width_px = TEXT_REGION.width as u32 * FULL_PAGE_SCALE;
    let page = source
        .render_section(&path, 0, page_width_px, None)
        .unwrap();
    let region = source
        .render_region(&path, 0, TEXT_REGION, region_width_px, None)
        .unwrap();
    let (page_width, _, page_pixels) = decoded(&page);
    let (width, height, region_pixels) = decoded(&region);
    let expected = crop(
        &page_pixels,
        page_width,
        TEXT_REGION.x as u32 * FULL_PAGE_SCALE,
        TEXT_REGION.y as u32 * FULL_PAGE_SCALE,
        width,
        height,
    );
    assert!(mean_channel_diff(&expected, &region_pixels) <= MAX_MEAN_CHANNEL_DIFF);
    assert!(region_pixels.iter().any(|channel| *channel < u8::MAX));
}

#[test]
fn region_width_is_clamped_to_the_domain_bounds() {
    let Some(source) = common::source() else {
        return;
    };
    let region = source
        .render_region(
            &common::phase0_pdf("prose"),
            0,
            TEXT_REGION,
            TOO_NARROW_WIDTH_PX,
            None,
        )
        .unwrap();
    assert_eq!(region.width_px, MIN_RENDER_WIDTH_PX);
    assert_eq!(decoded_size(&region), (region.width_px, region.height_px));
}

#[test]
fn region_outside_the_page_is_out_of_range() {
    let Some(source) = common::source() else {
        return;
    };
    assert_eq!(
        source.render_region(
            &common::phase0_pdf("prose"),
            0,
            OFF_PAGE_REGION,
            TARGET_WIDTH_PX,
            None
        ),
        Err(SourceError::SectionOutOfRange)
    );
}

#[test]
fn region_on_a_page_past_the_last_one_is_out_of_range() {
    let Some(source) = common::source() else {
        return;
    };
    assert_eq!(
        source.render_region(
            &common::phase0_pdf("prose"),
            FIXTURE_PAGES,
            TEXT_REGION,
            TARGET_WIDTH_PX,
            None
        ),
        Err(SourceError::SectionOutOfRange)
    );
}

#[test]
fn encrypted_pdf_needs_its_password_to_render_a_region() {
    let Some(source) = common::source() else {
        return;
    };
    assert_eq!(
        source.render_region(&locked_pdf(), 0, TEXT_REGION, TARGET_WIDTH_PX, None),
        Err(SourceError::Encrypted)
    );
    let password = DocumentPassword::new(LOCKED_PASSWORD.to_owned());
    let region = source
        .render_region(
            &locked_pdf(),
            0,
            TEXT_REGION,
            TARGET_WIDTH_PX,
            Some(&password),
        )
        .unwrap();
    assert_eq!(region.width_px, TARGET_WIDTH_PX);
}

#[test]
fn page_size_is_reported_in_points() {
    let Some(source) = common::source() else {
        return;
    };
    let size = source
        .page_size(&common::phase0_pdf("prose"), 0, None)
        .unwrap();
    assert_eq!(size.width_pt, PROSE_PAGE_WIDTH_PT);
    assert_eq!(size.height_pt, 612.0);
    assert_eq!(
        source.page_size(&common::phase0_pdf("prose"), FIXTURE_PAGES, None),
        Err(SourceError::SectionOutOfRange)
    );
}
