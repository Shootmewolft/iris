use std::collections::BTreeMap;

use crate::layout::{Bounds, Glyph, union_bounds};

pub const WORD_GAP_RATIO: f32 = 0.1;
pub const LINE_SPLIT_GAP_RATIO: f32 = 0.9;
pub const BACKTRACK_TOLERANCE_RATIO: f32 = 0.3;
pub const SAME_LINE_OVERLAP_RATIO: f32 = 0.5;
pub const MAX_JUSTIFIED_GAP_RATIO: f32 = 3.0;
pub const GUTTER_PROBE_RATIO: f32 = 2.0;
const HALF: f32 = 0.5;
pub const SUPERSCRIPT_SIZE_RATIO: f32 = 0.85;
pub const SUPERSCRIPT_RAISE_RATIO: f32 = 0.2;
pub const MEASURE_STEPS_PER_POINT: f32 = 10.0;
const FOOTNOTE_MARKERS: [char; 5] = ['*', '†', '‡', '§', '¶'];
const SPACE: char = ' ';

#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub glyphs: Vec<Glyph>,
    pub bounds: Bounds,
    pub baseline: f32,
    pub size: f32,
}

impl Line {
    pub fn from_glyphs(glyphs: Vec<Glyph>) -> Option<Line> {
        let bounds = union_bounds(glyphs.iter().map(|glyph| &glyph.bounds))?;
        let size = dominant(glyphs.iter().map(|glyph| glyph.size)).unwrap_or_default();
        let baseline = dominant(
            glyphs
                .iter()
                .filter(|glyph| glyph.size >= size * SUPERSCRIPT_SIZE_RATIO)
                .map(|glyph| glyph.baseline),
        )
        .unwrap_or(bounds.bottom);
        Some(Line {
            glyphs,
            bounds,
            baseline,
            size,
        })
    }

    pub fn text(&self) -> String {
        let mut text = String::new();
        let mut previous: Option<&Glyph> = None;
        for glyph in &self.glyphs {
            if let Some(before) = previous
                && glyph.bounds.x0 - before.bounds.x1 > WORD_GAP_RATIO * self.size
            {
                text.push(SPACE);
            }
            text.push(glyph.ch);
            previous = Some(glyph);
        }
        text
    }

    pub fn monospace_text(&self, origin_x: f32, cell_width: f32) -> String {
        let mut text = String::new();
        let mut previous: Option<&Glyph> = None;
        for glyph in &self.glyphs {
            let padding = match previous {
                None => cells_between(origin_x, glyph.bounds.x0, cell_width),
                Some(before) if glyph.bounds.x0 - before.bounds.x1 > WORD_GAP_RATIO * self.size => {
                    cells_between(before.bounds.x1, glyph.bounds.x0, cell_width).max(1)
                }
                Some(_) => 0,
            };
            text.extend(std::iter::repeat_n(SPACE, padding));
            text.push(glyph.ch);
            previous = Some(glyph);
        }
        text
    }

    pub fn ratio(&self, predicate: impl Fn(&Glyph) -> bool) -> f32 {
        if self.glyphs.is_empty() {
            return 0.0;
        }
        let matching = self.glyphs.iter().filter(|glyph| predicate(glyph)).count();
        count_as_f32(matching) / count_as_f32(self.glyphs.len())
    }

    pub fn first_char(&self) -> Option<char> {
        self.glyphs.first().map(|glyph| glyph.ch)
    }
}

pub fn count_as_f32(count: usize) -> f32 {
    count as f32
}

fn cells_between(origin_x: f32, x: f32, cell_width: f32) -> usize {
    if cell_width <= 0.0 || x <= origin_x {
        return 0;
    }
    ((x - origin_x) / cell_width).round() as usize
}

fn measure_key(value: f32) -> i64 {
    (value * MEASURE_STEPS_PER_POINT).round() as i64
}

pub fn dominant(values: impl Iterator<Item = f32>) -> Option<f32> {
    let mut counts: BTreeMap<i64, (usize, f32)> = BTreeMap::new();
    for value in values {
        let entry = counts.entry(measure_key(value)).or_insert((0, value));
        entry.0 += 1;
    }
    counts
        .into_values()
        .fold(None, |best: Option<(usize, f32)>, candidate| match best {
            Some(current) if current.0 >= candidate.0 => Some(current),
            _ => Some(candidate),
        })
        .map(|(_, value)| value)
}

fn same_band(a: &Bounds, b: &Bounds) -> bool {
    let smaller = a.height().min(b.height());
    smaller > 0.0 && a.vertical_overlap(b) >= SAME_LINE_OVERLAP_RATIO * smaller
}

fn continues(line: &[Glyph], bounds: &Bounds, glyph: &Glyph) -> bool {
    let Some(last) = line.last() else {
        return false;
    };
    same_band(bounds, &glyph.bounds)
        && follows(&last.bounds, &glyph.bounds, last.size.max(glyph.size))
}

fn follows(previous: &Bounds, next: &Bounds, size: f32) -> bool {
    let gap = next.x0 - previous.x1;
    next.x0 >= previous.x0 - BACKTRACK_TOLERANCE_RATIO * size && gap <= LINE_SPLIT_GAP_RATIO * size
}

fn is_superscript_marker(glyph: &Glyph, line: &Line) -> bool {
    let marker = glyph.ch.is_ascii_digit() || FOOTNOTE_MARKERS.contains(&glyph.ch);
    marker
        && glyph.size < line.size * SUPERSCRIPT_SIZE_RATIO
        && glyph.baseline < line.baseline - SUPERSCRIPT_RAISE_RATIO * line.size
}

fn strip_superscript_markers(line: Line) -> Option<Line> {
    let kept: Vec<Glyph> = line
        .glyphs
        .iter()
        .filter(|glyph| !is_superscript_marker(glyph, &line))
        .copied()
        .collect();
    if kept.len() == line.glyphs.len() {
        return Some(line);
    }
    Line::from_glyphs(kept)
}

fn mergeable(left: &Line, right: &Line) -> bool {
    let size = left.size.max(right.size);
    let gap = right.bounds.x0 - left.bounds.x1;
    same_band(&left.bounds, &right.bounds)
        && gap >= -BACKTRACK_TOLERANCE_RATIO * size
        && gap <= LINE_SPLIT_GAP_RATIO * size
}

fn merge_fragments(mut lines: Vec<Line>) -> Vec<Line> {
    loop {
        let pair = (0..lines.len()).find_map(|left| {
            (0..lines.len())
                .find(|&right| right != left && mergeable(&lines[left], &lines[right]))
                .map(|right| (left, right))
        });
        let Some((left, right)) = pair else {
            return lines;
        };
        let moved = lines[right].glyphs.clone();
        let mut glyphs = lines[left].glyphs.clone();
        glyphs.extend(moved);
        let merged = Line::from_glyphs(glyphs);
        let (first, second) = if left < right {
            (left, right)
        } else {
            (right, left)
        };
        lines.remove(second);
        lines.remove(first);
        if let Some(line) = merged {
            lines.insert(first, line);
        }
    }
}

fn crossed(lines: &[Line], skip: [usize; 2], x: f32, line: &Line, above: bool) -> bool {
    let reach = GUTTER_PROBE_RATIO * line.size;
    lines.iter().enumerate().any(|(index, other)| {
        let distance = if above {
            line.bounds.top - other.bounds.bottom
        } else {
            other.bounds.top - line.bounds.bottom
        };
        !skip.contains(&index)
            && other.bounds.x0 < x
            && other.bounds.x1 > x
            && distance >= -line.size * SAME_LINE_OVERLAP_RATIO
            && distance <= reach
            && !same_band(&other.bounds, &line.bounds)
    })
}

fn justified_pair(lines: &[Line]) -> Option<(usize, usize)> {
    (0..lines.len()).find_map(|left| {
        (0..lines.len())
            .find(|&right| {
                let (a, b) = (&lines[left], &lines[right]);
                let gap = b.bounds.x0 - a.bounds.x1;
                let size = a.size.max(b.size);
                let middle = (a.bounds.x1 + b.bounds.x0) * HALF;
                right != left
                    && same_band(&a.bounds, &b.bounds)
                    && gap > 0.0
                    && gap <= MAX_JUSTIFIED_GAP_RATIO * size
                    && crossed(lines, [left, right], middle, a, true)
                    && crossed(lines, [left, right], middle, a, false)
            })
            .map(|right| (left, right))
    })
}

fn rejoin_justified_gaps(mut lines: Vec<Line>) -> Vec<Line> {
    while let Some((left, right)) = justified_pair(&lines) {
        let mut glyphs = lines[left].glyphs.clone();
        glyphs.extend(lines[right].glyphs.iter().copied());
        let (first, second) = if left < right {
            (left, right)
        } else {
            (right, left)
        };
        lines.remove(second);
        lines.remove(first);
        if let Some(line) = Line::from_glyphs(glyphs) {
            lines.insert(first, line);
        }
    }
    lines
}

pub fn group_lines(glyphs: &[Glyph]) -> Vec<Line> {
    let mut fragments: Vec<Vec<Glyph>> = Vec::new();
    let mut current: Vec<Glyph> = Vec::new();
    let mut current_bounds: Option<Bounds> = None;
    for glyph in glyphs {
        let joins = current_bounds.is_some_and(|bounds| continues(&current, &bounds, glyph));
        if !joins && !current.is_empty() {
            fragments.push(std::mem::take(&mut current));
            current_bounds = None;
        }
        current_bounds = Some(match current_bounds {
            Some(bounds) => bounds.union(&glyph.bounds),
            None => glyph.bounds,
        });
        current.push(*glyph);
    }
    if !current.is_empty() {
        fragments.push(current);
    }
    let lines = fragments
        .into_iter()
        .filter_map(Line::from_glyphs)
        .collect();
    let mut merged: Vec<Line> = rejoin_justified_gaps(merge_fragments(lines))
        .into_iter()
        .filter_map(strip_superscript_markers)
        .collect();
    merged.sort_by(|a, b| {
        a.bounds
            .top
            .total_cmp(&b.bounds.top)
            .then(a.bounds.x0.total_cmp(&b.bounds.x0))
    });
    merged
}

#[cfg(test)]
pub mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::layout::FontTraits;

    pub const BODY: f32 = 10.0;
    pub const ADVANCE: f32 = 5.0;

    pub fn glyph_at(ch: char, x: f32, baseline: f32, size: f32) -> Glyph {
        Glyph {
            ch,
            bounds: Bounds {
                x0: x,
                x1: x + size * 0.5,
                top: baseline - size * 0.8,
                bottom: baseline + size * 0.2,
            },
            baseline,
            size,
            font: FontTraits::default(),
        }
    }

    pub fn word_glyphs(text: &str, x: f32, baseline: f32, size: f32) -> Vec<Glyph> {
        let advance = size * 0.5;
        let space = size * 0.3;
        let mut glyphs = Vec::new();
        let mut cursor = x;
        for ch in text.chars() {
            if ch == ' ' {
                cursor += space;
                continue;
            }
            glyphs.push(glyph_at(ch, cursor, baseline, size));
            cursor += advance;
        }
        glyphs
    }

    #[test]
    fn glyphs_on_one_baseline_form_one_line_with_word_spaces() {
        let lines = group_lines(&word_glyphs("the small lights", 50.0, 100.0, BODY));
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text(), "the small lights");
    }

    #[test]
    fn different_baselines_form_separate_lines_sorted_top_down() {
        let mut glyphs = word_glyphs("second", 50.0, 120.0, BODY);
        glyphs.extend(word_glyphs("first", 50.0, 100.0, BODY));
        let lines = group_lines(&glyphs);
        let texts: Vec<String> = lines.iter().map(Line::text).collect();
        assert_eq!(texts, vec!["first", "second"]);
    }

    #[test]
    fn wide_horizontal_gap_splits_columns_on_the_same_baseline() {
        let mut glyphs = word_glyphs("left", 50.0, 100.0, BODY);
        glyphs.extend(word_glyphs(
            "right",
            50.0 + 4.0 * ADVANCE + 2.0 * BODY,
            100.0,
            BODY,
        ));
        let lines = group_lines(&glyphs);
        let texts: Vec<String> = lines.iter().map(Line::text).collect();
        assert_eq!(texts, vec!["left", "right"]);
    }

    #[test]
    fn out_of_order_fragments_on_one_baseline_are_merged() {
        let mut glyphs = word_glyphs("world", 50.0 + 5.0 * ADVANCE + 3.0, 100.0, BODY);
        glyphs.extend(word_glyphs("hello", 50.0, 100.0, BODY));
        let lines = group_lines(&glyphs);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text(), "hello world");
    }

    #[test]
    fn decomposed_ligature_glyphs_sharing_one_box_stay_in_the_line() {
        let mut glyphs = word_glyphs("the", 50.0, 100.0, BODY);
        let ligature_x = 50.0 + 3.0 * ADVANCE + 3.0;
        glyphs.push(glyph_at('f', ligature_x, 100.0, BODY));
        glyphs.push(glyph_at('i', ligature_x, 100.0, BODY));
        glyphs.extend(word_glyphs("rst", ligature_x + ADVANCE, 100.0, BODY));
        let lines = group_lines(&glyphs);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text(), "the first");
    }

    #[test]
    fn wide_justified_space_inside_a_column_is_rejoined() {
        let mut glyphs = word_glyphs("the line above runs across", 50.0, 100.0, BODY);
        glyphs.extend(word_glyphs("Table", 50.0, 112.0, BODY));
        glyphs.extend(word_glyphs(
            "Terminology",
            50.0 + 5.0 * ADVANCE + 1.3 * BODY,
            112.0,
            BODY,
        ));
        glyphs.extend(word_glyphs("the line below runs across", 50.0, 124.0, BODY));
        let texts: Vec<String> = group_lines(&glyphs).iter().map(Line::text).collect();
        assert_eq!(
            texts,
            vec![
                "the line above runs across",
                "Table Terminology",
                "the line below runs across"
            ]
        );
    }

    #[test]
    fn column_gutter_stays_split_below_a_full_width_line() {
        let right = 50.0 + 10.0 * ADVANCE + 1.6 * BODY;
        let mut glyphs = word_glyphs(
            "a full width abstract line that spans both",
            50.0,
            100.0,
            BODY,
        );
        for row in 1..4_u8 {
            let baseline = 100.0 + 12.0 * f32::from(row);
            glyphs.extend(word_glyphs("left words", 50.0, baseline, BODY));
            glyphs.extend(word_glyphs("right words", right, baseline, BODY));
        }
        let lines = group_lines(&glyphs);
        assert_eq!(lines.len(), 7);
    }

    #[test]
    fn raised_small_footnote_digit_is_dropped() {
        let mut glyphs = word_glyphs("fail.", 50.0, 100.0, BODY);
        glyphs.push(glyph_at('1', 50.0 + 5.0 * ADVANCE, 96.0, 7.0));
        let lines = group_lines(&glyphs);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text(), "fail.");
    }

    #[test]
    fn monospace_text_restores_indentation_and_inner_spacing() {
        let cell = 4.7;
        let mut glyphs = Vec::new();
        for (offset, ch) in [(4_u8, 'f'), (5, '='), (7, 'v')] {
            glyphs.push(glyph_at(ch, 70.0 + cell * f32::from(offset), 100.0, 9.0));
        }
        let line = Line::from_glyphs(glyphs).unwrap();
        assert_eq!(line.monospace_text(70.0, cell), "    f= v");
    }
}
