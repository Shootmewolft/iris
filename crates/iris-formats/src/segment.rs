use std::ops::Range;

use iris_domain::document::BlockKind;
use iris_domain::library::ExtractedBlock;
use iris_domain::ports::{BlockTranslation, WriteError};
use iris_domain::table::TableGrid;

use crate::sections::flow_sections;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TextSlot {
    pub(crate) path: Vec<usize>,
    pub(crate) range: Range<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Target {
    Text(TextSlot),
    Table(Vec<Vec<Vec<TextSlot>>>),
    Fixed,
    Image(String),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Segment {
    pub(crate) kind: BlockKind,
    pub(crate) text: String,
    pub(crate) target: Target,
}

impl Segment {
    pub(crate) fn text(kind: BlockKind, text: String, slot: TextSlot) -> Segment {
        Segment {
            kind,
            text,
            target: Target::Text(slot),
        }
    }

    pub(crate) fn table(grid: &TableGrid, cells: Vec<Vec<Vec<TextSlot>>>) -> Segment {
        Segment {
            kind: BlockKind::Table,
            text: grid.to_json(),
            target: Target::Table(cells),
        }
    }

    pub(crate) fn block(&self) -> ExtractedBlock {
        ExtractedBlock {
            kind: self.kind,
            text: self.text.clone(),
            rect: None,
            ocr_confidence: None,
        }
    }
}

pub(crate) fn normalize_whitespace(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(crate) fn pad_rows<T: Clone>(rows: &mut [Vec<T>], filler: &T) {
    let width = rows.iter().map(Vec::len).max().unwrap_or_default();
    for row in rows {
        row.resize(width, filler.clone());
    }
}

pub(crate) fn empty_cell() -> iris_domain::table::TableCell {
    iris_domain::table::TableCell {
        text: String::new(),
    }
}

pub(crate) struct Located<'a> {
    pub(crate) index: usize,
    pub(crate) translation: &'a BlockTranslation,
}

pub(crate) fn locate_flow<'a>(
    segments: &[Segment],
    translations: &'a [BlockTranslation],
) -> Result<Vec<Located<'a>>, WriteError> {
    let kinds: Vec<BlockKind> = segments.iter().map(|segment| segment.kind).collect();
    let sections = flow_sections(&kinds);
    translations
        .iter()
        .map(|translation| {
            let range = usize::try_from(translation.section)
                .ok()
                .and_then(|section| sections.get(section))
                .ok_or_else(|| unknown(translation))?;
            let index = usize::try_from(translation.order)
                .ok()
                .and_then(|order| range.start.checked_add(order))
                .filter(|index| *index < range.end)
                .ok_or_else(|| unknown(translation))?;
            Ok(Located { index, translation })
        })
        .collect()
}

pub(crate) fn locate_in_section<'a>(
    segments: &[Segment],
    translations: &[&'a BlockTranslation],
) -> Result<Vec<Located<'a>>, WriteError> {
    translations
        .iter()
        .map(|translation| {
            usize::try_from(translation.order)
                .ok()
                .filter(|index| *index < segments.len())
                .map(|index| Located { index, translation })
                .ok_or_else(|| unknown(translation))
        })
        .collect()
}

pub(crate) fn unknown(translation: &BlockTranslation) -> WriteError {
    WriteError::UnknownBlock {
        section: translation.section,
        order: translation.order,
    }
}

fn invalid(translation: &BlockTranslation) -> WriteError {
    WriteError::InvalidTranslation {
        section: translation.section,
        order: translation.order,
    }
}

const LINE_BREAK: char = '\n';

pub(crate) fn plan_replacements(
    segments: &[Segment],
    located: &[Located<'_>],
) -> Result<Vec<(TextSlot, String)>, WriteError> {
    let mut ordered: Vec<&Located<'_>> = located.iter().collect();
    ordered.sort_by_key(|entry| entry.index);
    let mut plan = Vec::new();
    for entry in ordered {
        let Some(text) = &entry.translation.text else {
            continue;
        };
        let segment = segments
            .get(entry.index)
            .ok_or_else(|| unknown(entry.translation))?;
        match &segment.target {
            Target::Text(slot) => plan.push((slot.clone(), text.clone())),
            Target::Table(cells) => {
                let grid = TableGrid::from_json(text).map_err(|_| invalid(entry.translation))?;
                let same_shape = grid.rows.len() == cells.len()
                    && grid
                        .rows
                        .iter()
                        .zip(cells)
                        .all(|(row, slots)| row.len() == slots.len());
                if !same_shape {
                    return Err(invalid(entry.translation));
                }
                for (row, slots) in grid.rows.iter().zip(cells) {
                    for (cell, cell_slots) in row.iter().zip(slots) {
                        plan.extend(distribute(&cell.text, cell_slots));
                    }
                }
            }
            Target::Fixed | Target::Image(_) => return Err(invalid(entry.translation)),
        }
    }
    Ok(plan)
}

fn distribute(text: &str, slots: &[TextSlot]) -> Vec<(TextSlot, String)> {
    let lines: Vec<&str> = text.split(LINE_BREAK).collect();
    if lines.len() == slots.len() {
        return slots
            .iter()
            .cloned()
            .zip(lines.into_iter().map(str::to_owned))
            .collect();
    }
    slots
        .iter()
        .enumerate()
        .map(|(index, slot)| {
            let value = if index == 0 {
                text.to_owned()
            } else {
                String::new()
            };
            (slot.clone(), value)
        })
        .collect()
}
