#![allow(dead_code, clippy::expect_used)]

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use iris_domain::library::ExtractedBlock;
use iris_domain::ports::DocumentSource;
use iris_formats::FormatSource;

pub const DOCX: &str = "sample.docx";
pub const EPUB: &str = "sample.epub";
pub const ODT: &str = "sample.odt";
pub const MARKDOWN: &str = "sample.md";
pub const TEXT: &str = "sample.txt";
pub const HTML: &str = "sample.html";

pub fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/formats")
        .join(name)
}

pub fn all_blocks(path: &Path) -> Vec<Vec<ExtractedBlock>> {
    let source = FormatSource::new();
    let info = source.probe(path, None).expect("probe");
    (0..info.section_count)
        .map(|section| {
            source
                .extract_section(path, section, None)
                .expect("extract")
        })
        .collect()
}

pub fn render(sections: &[Vec<ExtractedBlock>]) -> String {
    let mut out = String::new();
    for (section, blocks) in sections.iter().enumerate() {
        let _ = writeln!(out, "## section {section}");
        for (order, block) in blocks.iter().enumerate() {
            let _ = writeln!(
                out,
                "{order} {:?} rect={} | {}",
                block.kind,
                block.rect.is_some(),
                block.text
            );
        }
    }
    out
}
