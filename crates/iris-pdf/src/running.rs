use crate::lines::Line;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PageLines {
    pub height: f32,
    pub lines: Vec<Line>,
}

pub const MARGIN_BAND_RATIO: f32 = 0.12;
pub const POSITION_TOLERANCE_RATIO: f32 = 0.5;
const DIGIT_PLACEHOLDER: char = '#';
const ROMAN_NUMERAL_CHARS: [char; 7] = ['i', 'v', 'x', 'l', 'c', 'd', 'm'];
const MAX_ROMAN_PAGE_NUMBER_CHARS: usize = 6;

#[derive(Debug, Clone, PartialEq)]
struct MarginLine {
    key: String,
    top: f32,
    tolerance: f32,
}

fn running_key(line: &Line) -> String {
    line.glyphs
        .iter()
        .flat_map(|glyph| glyph.ch.to_lowercase())
        .map(|ch| {
            if ch.is_ascii_digit() {
                DIGIT_PLACEHOLDER
            } else {
                ch
            }
        })
        .collect()
}

fn in_margin_band(line: &Line, height: f32) -> bool {
    let band = height * MARGIN_BAND_RATIO;
    line.bounds.top < band || line.bounds.bottom > height - band
}

fn margin_lines(page: &PageLines) -> Vec<MarginLine> {
    page.lines
        .iter()
        .filter(|line| in_margin_band(line, page.height))
        .map(|line| MarginLine {
            key: running_key(line),
            top: line.bounds.top,
            tolerance: line.size * POSITION_TOLERANCE_RATIO,
        })
        .collect()
}

fn is_page_number_key(key: &str) -> bool {
    let digits = !key.is_empty() && key.chars().all(|ch| ch == DIGIT_PLACEHOLDER);
    let roman = !key.is_empty()
        && key.chars().count() <= MAX_ROMAN_PAGE_NUMBER_CHARS
        && key.chars().all(|ch| ROMAN_NUMERAL_CHARS.contains(&ch));
    digits || roman
}

fn is_extreme_line(line: &Line, page: &PageLines) -> bool {
    let topmost = page
        .lines
        .iter()
        .all(|other| other.bounds.top >= line.bounds.top);
    let bottommost = page
        .lines
        .iter()
        .all(|other| other.bounds.bottom <= line.bounds.bottom);
    topmost || bottommost
}

fn repeated(candidate: &MarginLine, neighbour: &[MarginLine]) -> bool {
    neighbour.iter().any(|other| {
        other.key == candidate.key
            && (other.top - candidate.top).abs() <= candidate.tolerance.max(other.tolerance)
    })
}

pub fn remove_running_lines(target: &PageLines, neighbours: &[&PageLines]) -> Vec<Line> {
    let neighbour_margins: Vec<Vec<MarginLine>> =
        neighbours.iter().map(|page| margin_lines(page)).collect();
    target
        .lines
        .iter()
        .filter(|line| {
            if !in_margin_band(line, target.height) {
                return true;
            }
            let candidate = MarginLine {
                key: running_key(line),
                top: line.bounds.top,
                tolerance: line.size * POSITION_TOLERANCE_RATIO,
            };
            let lone_page_number =
                is_page_number_key(&candidate.key) && is_extreme_line(line, target);
            let running = neighbour_margins
                .iter()
                .any(|margins| repeated(&candidate, margins));
            !(lone_page_number || running)
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::lines::group_lines;
    use crate::lines::tests::{BODY, word_glyphs};

    const PAGE_HEIGHT: f32 = 600.0;

    fn page(rows: &[(&str, f32)]) -> PageLines {
        let glyphs: Vec<_> = rows
            .iter()
            .flat_map(|(text, baseline)| word_glyphs(text, 60.0, *baseline, BODY))
            .collect();
        PageLines {
            height: PAGE_HEIGHT,
            lines: group_lines(&glyphs),
        }
    }

    fn texts(lines: &[Line]) -> Vec<String> {
        lines.iter().map(Line::text).collect()
    }

    #[test]
    fn header_repeated_with_other_page_number_is_removed() {
        let current = page(&[("Tiny Store 1", 30.0), ("body text here", 300.0)]);
        let next = page(&[("Tiny Store 2", 30.0), ("other body", 300.0)]);
        let kept = remove_running_lines(&current, &[&next]);
        assert_eq!(texts(&kept), vec!["body text here"]);
    }

    #[test]
    fn repeated_text_at_another_position_is_kept() {
        let current = page(&[("Tiny Store", 30.0), ("body", 300.0)]);
        let next = page(&[("Tiny Store", 80.0), ("body", 300.0)]);
        let kept = remove_running_lines(&current, &[&next]);
        assert_eq!(texts(&kept), vec!["Tiny Store", "body"]);
    }

    #[test]
    fn repeated_body_line_outside_margins_is_kept() {
        let current = page(&[("same sentence", 300.0)]);
        let next = page(&[("same sentence", 300.0)]);
        let kept = remove_running_lines(&current, &[&next]);
        assert_eq!(texts(&kept), vec!["same sentence"]);
    }

    #[test]
    fn lone_page_number_at_page_bottom_is_removed_without_neighbours() {
        let current = page(&[("body text", 300.0), ("12", 580.0)]);
        let kept = remove_running_lines(&current, &[]);
        assert_eq!(texts(&kept), vec!["body text"]);
    }

    #[test]
    fn unrepeated_margin_line_is_kept() {
        let current = page(&[("A Title", 30.0), ("body", 300.0)]);
        let kept = remove_running_lines(&current, &[]);
        assert_eq!(texts(&kept), vec!["A Title", "body"]);
    }
}
