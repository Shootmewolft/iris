use std::ops::Range;

use iris_domain::document::BlockKind;

pub const BLOCKS_PER_SECTION: usize = 12;
pub const MIN_BLOCKS_BEFORE_HEADING_BREAK: usize = 4;

pub fn flow_sections(kinds: &[BlockKind]) -> Vec<Range<usize>> {
    let mut sections = Vec::new();
    let mut start = 0;
    for (index, kind) in kinds.iter().enumerate() {
        let filled = index - start;
        let full = filled >= BLOCKS_PER_SECTION;
        let heading_break =
            *kind == BlockKind::Heading && filled >= MIN_BLOCKS_BEFORE_HEADING_BREAK;
        if full || heading_break {
            sections.push(start..index);
            start = index;
        }
    }
    if start < kinds.len() || sections.is_empty() {
        sections.push(start..kinds.len());
    }
    sections
}
