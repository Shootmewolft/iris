use iris_domain::document::BlockKind;
use iris_formats::sections::{BLOCKS_PER_SECTION, MIN_BLOCKS_BEFORE_HEADING_BREAK, flow_sections};

fn paragraphs(count: usize) -> Vec<BlockKind> {
    vec![BlockKind::Paragraph; count]
}

#[test]
fn empty_document_has_one_empty_section() {
    assert_eq!(flow_sections(&[]), vec![0..0]);
}

#[test]
fn blocks_fill_sections_of_fixed_size() {
    let kinds = paragraphs(BLOCKS_PER_SECTION * 2 + 1);
    assert_eq!(
        flow_sections(&kinds),
        vec![
            0..BLOCKS_PER_SECTION,
            BLOCKS_PER_SECTION..BLOCKS_PER_SECTION * 2,
            BLOCKS_PER_SECTION * 2..BLOCKS_PER_SECTION * 2 + 1,
        ]
    );
}

#[test]
fn heading_starts_new_section_once_section_has_minimum_blocks() {
    let mut kinds = paragraphs(MIN_BLOCKS_BEFORE_HEADING_BREAK);
    kinds.push(BlockKind::Heading);
    kinds.push(BlockKind::Paragraph);
    let split = MIN_BLOCKS_BEFORE_HEADING_BREAK;
    assert_eq!(flow_sections(&kinds), vec![0..split, split..split + 2]);
}

#[test]
fn heading_stays_in_section_shorter_than_minimum() {
    let mut kinds = paragraphs(MIN_BLOCKS_BEFORE_HEADING_BREAK - 1);
    kinds.push(BlockKind::Heading);
    kinds.push(BlockKind::Paragraph);
    let total = kinds.len();
    assert_eq!(flow_sections(&kinds), vec![0..total]);
}

#[test]
fn leading_heading_never_creates_empty_section() {
    let mut kinds = vec![BlockKind::Heading];
    kinds.extend(paragraphs(2));
    assert_eq!(flow_sections(&kinds), vec![0..3]);
}
