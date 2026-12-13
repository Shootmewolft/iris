use iris_domain::table::{TableCell, TableGrid};

use crate::blocks::{BOLD_LINE_RATIO, MATH_LINE_RATIO, MONOSPACE_LINE_RATIO};
use crate::layout::{Bounds, union_bounds};
use crate::lines::{Line, count_as_f32};

pub const ROW_BASELINE_TOLERANCE_RATIO: f32 = 0.4;
pub const MAX_CELL_WIDTH_RATIO: f32 = 20.0;
pub const MAX_ROW_GAP_RATIO: f32 = 2.6;
pub const MAX_SANDWICHED_ROWS: usize = 1;
pub const MIN_TABLE_ROWS: usize = 2;
pub const MIN_TABLE_COLUMNS: usize = 2;
pub const MIN_COLUMN_CELLS: usize = 2;
pub const MIN_ROW_FILL_RATIO: f32 = 0.5;
pub const RULE_SPAN_RATIO: f32 = 0.8;
pub const RULE_REACH_RATIO: f32 = 1.5;
const MIN_ROW_CELLS: usize = 2;
const HALF: f32 = 0.5;

#[derive(Debug, Clone, PartialEq)]
pub struct DetectedTable {
    pub bounds: Bounds,
    pub grid: Option<TableGrid>,
}

#[derive(Debug, Clone)]
struct Row {
    baseline: f32,
    size: f32,
    cells: Vec<Line>,
}

impl Row {
    fn is_multi_cell(&self) -> bool {
        self.cells.len() >= MIN_ROW_CELLS
    }

    fn bounds(&self) -> Option<Bounds> {
        union_bounds(self.cells.iter().map(|cell| &cell.bounds))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Column {
    x0: f32,
    x1: f32,
}

fn is_cell_candidate(line: &Line) -> bool {
    line.bounds.width() <= MAX_CELL_WIDTH_RATIO * line.size
        && line.ratio(|glyph| glyph.font.monospace) < MONOSPACE_LINE_RATIO
        && line.ratio(|glyph| glyph.font.math) < MATH_LINE_RATIO
}

fn group_rows(mut candidates: Vec<Line>) -> Vec<Row> {
    candidates.sort_by(|a, b| a.baseline.total_cmp(&b.baseline));
    let mut rows: Vec<Row> = Vec::new();
    for line in candidates {
        match rows.last_mut() {
            Some(row)
                if (line.baseline - row.baseline).abs()
                    <= ROW_BASELINE_TOLERANCE_RATIO * row.size.max(line.size) =>
            {
                row.size = row.size.max(line.size);
                row.cells.push(line);
            }
            _ => rows.push(Row {
                baseline: line.baseline,
                size: line.size,
                cells: vec![line],
            }),
        }
    }
    for row in &mut rows {
        row.cells
            .sort_by(|a, b| a.bounds.x0.total_cmp(&b.bounds.x0));
    }
    rows
}

fn close_run(run: Vec<Row>, runs: &mut Vec<Vec<Row>>, leftovers: &mut Vec<Line>) {
    let multi_rows = run.iter().filter(|row| row.is_multi_cell()).count();
    if multi_rows >= MIN_TABLE_ROWS {
        runs.push(run);
    } else {
        leftovers.extend(run.into_iter().flat_map(|row| row.cells));
    }
}

fn split_runs(rows: Vec<Row>) -> (Vec<Vec<Row>>, Vec<Line>) {
    let mut runs = Vec::new();
    let mut leftovers = Vec::new();
    let mut current: Vec<Row> = Vec::new();
    let mut pending: Vec<Row> = Vec::new();
    let mut previous: Option<(f32, f32)> = None;
    for row in rows {
        let near = previous.is_some_and(|(baseline, size)| {
            row.baseline - baseline <= MAX_ROW_GAP_RATIO * size.max(row.size)
        });
        previous = Some((row.baseline, row.size));
        if !near {
            close_run(std::mem::take(&mut current), &mut runs, &mut leftovers);
            leftovers.extend(pending.drain(..).flat_map(|row| row.cells));
        }
        if row.is_multi_cell() {
            if current.is_empty() {
                leftovers.extend(pending.drain(..).flat_map(|row| row.cells));
            } else {
                current.append(&mut pending);
            }
            current.push(row);
        } else if current.is_empty() {
            leftovers.extend(row.cells);
        } else {
            pending.push(row);
            if pending.len() > MAX_SANDWICHED_ROWS {
                close_run(std::mem::take(&mut current), &mut runs, &mut leftovers);
                leftovers.extend(pending.drain(..).flat_map(|row| row.cells));
            }
        }
    }
    close_run(current, &mut runs, &mut leftovers);
    leftovers.extend(pending.into_iter().flat_map(|row| row.cells));
    (runs, leftovers)
}

fn columns_of(rows: &[Row]) -> Vec<Column> {
    let mut spans: Vec<Column> = rows
        .iter()
        .filter(|row| row.is_multi_cell())
        .flat_map(|row| row.cells.iter())
        .map(|cell| Column {
            x0: cell.bounds.x0,
            x1: cell.bounds.x1,
        })
        .collect();
    spans.sort_by(|a, b| a.x0.total_cmp(&b.x0));
    let mut columns: Vec<Column> = Vec::new();
    for span in spans {
        match columns.last_mut() {
            Some(column) if span.x0 <= column.x1 => column.x1 = column.x1.max(span.x1),
            _ => columns.push(span),
        }
    }
    columns
}

fn spanned_columns(columns: &[Column], cell: &Line) -> Vec<usize> {
    columns
        .iter()
        .enumerate()
        .filter(|(_, column)| cell.bounds.x0 <= column.x1 && cell.bounds.x1 >= column.x0)
        .map(|(index, _)| index)
        .collect()
}

fn column_index(columns: &[Column], cell: &Line) -> Option<usize> {
    match spanned_columns(columns, cell).as_slice() {
        [single] => Some(*single),
        _ => None,
    }
}

fn trim_sparse_columns(rows: Vec<Row>) -> Option<(Vec<Row>, Vec<Line>)> {
    let columns = columns_of(&rows);
    let mut counts = vec![0_usize; columns.len()];
    for cell in rows
        .iter()
        .filter(|row| row.is_multi_cell())
        .flat_map(|row| row.cells.iter())
    {
        if let Some(index) = column_index(&columns, cell) {
            counts[index] += 1;
        }
    }
    let dense: Vec<usize> = (0..columns.len())
        .filter(|index| counts[*index] >= MIN_COLUMN_CELLS)
        .collect();
    if dense.len() < MIN_TABLE_COLUMNS {
        return None;
    }
    let span = Column {
        x0: columns[*dense.first()?].x0,
        x1: columns[*dense.last()?].x1,
    };
    let mut leftovers = Vec::new();
    let mut kept_rows = Vec::new();
    for mut row in rows {
        let (inside, outside): (Vec<Line>, Vec<Line>) = row
            .cells
            .into_iter()
            .partition(|cell| cell.bounds.x0 <= span.x1 && cell.bounds.x1 >= span.x0);
        leftovers.extend(outside);
        if !inside.is_empty() {
            row.cells = inside;
            kept_rows.push(row);
        }
    }
    Some((kept_rows, leftovers))
}

fn is_spanning_rule(rule: &Bounds, bounds: &Bounds) -> bool {
    rule.horizontal_overlap(bounds) >= RULE_SPAN_RATIO * bounds.width()
}

fn with_rules(bounds: Bounds, rules: &[Bounds], size: f32) -> Bounds {
    let reach = RULE_REACH_RATIO * size;
    rules
        .iter()
        .filter(|rule| is_spanning_rule(rule, &bounds))
        .filter(|rule| rule.bottom >= bounds.top - reach && rule.top <= bounds.bottom + reach)
        .fold(bounds, |acc, rule| acc.union(rule))
}

fn header_rows(rows: &[Row], rules: &[Bounds], bounds: &Bounds) -> usize {
    let row_bounds: Vec<Bounds> = rows.iter().filter_map(Row::bounds).collect();
    let (Some(first), Some(last)) = (row_bounds.first(), row_bounds.last()) else {
        return 0;
    };
    let interior = rules
        .iter()
        .filter(|rule| is_spanning_rule(rule, bounds))
        .map(|rule| (rule.top + rule.bottom) * HALF)
        .filter(|middle| *middle > first.bottom && *middle < last.top)
        .min_by(f32::total_cmp);
    if let Some(middle) = interior {
        return row_bounds
            .iter()
            .filter(|bounds| bounds.bottom <= middle)
            .count();
    }
    let bold_first = rows.first().is_some_and(|row| {
        row.cells
            .iter()
            .all(|cell| cell.ratio(|glyph| glyph.font.bold) >= BOLD_LINE_RATIO)
    });
    usize::from(bold_first)
}

fn confident_grid(rows: &[Row], columns: &[Column]) -> Option<Vec<Vec<TableCell>>> {
    let mut grid = Vec::with_capacity(rows.len());
    for row in rows {
        let mut cells: Vec<Option<String>> = vec![None; columns.len()];
        for cell in &row.cells {
            let slot = cells.get_mut(column_index(columns, cell)?)?;
            if slot.is_some() {
                return None;
            }
            *slot = Some(cell.text());
        }
        let filled = cells.iter().filter(|cell| cell.is_some()).count();
        if count_as_f32(filled) < MIN_ROW_FILL_RATIO * count_as_f32(columns.len()) {
            return None;
        }
        grid.push(
            cells
                .into_iter()
                .map(|text| TableCell {
                    text: text.unwrap_or_default(),
                })
                .collect(),
        );
    }
    Some(grid)
}

fn build_table(rows: Vec<Row>, rules: &[Bounds]) -> Result<(DetectedTable, Vec<Line>), Vec<Line>> {
    let all_cells = |rows: Vec<Row>| rows.into_iter().flat_map(|row| row.cells).collect();
    let Some((rows, leftovers)) = trim_sparse_columns(rows.clone()) else {
        return Err(all_cells(rows));
    };
    let multi_rows = rows.iter().filter(|row| row.is_multi_cell()).count();
    let cell_bounds = union_bounds(
        rows.iter()
            .flat_map(|row| row.cells.iter().map(|cell| &cell.bounds)),
    );
    let (Some(cell_bounds), true) = (cell_bounds, multi_rows >= MIN_TABLE_ROWS) else {
        let mut lines: Vec<Line> = all_cells(rows);
        lines.extend(leftovers);
        return Err(lines);
    };
    let size = rows.iter().map(|row| row.size).fold(0.0, f32::max);
    let bounds = with_rules(cell_bounds, rules, size);
    let columns = columns_of(&rows);
    let grid = confident_grid(&rows, &columns).map(|cells| TableGrid {
        header_rows: header_rows(&rows, rules, &cell_bounds),
        rows: cells,
    });
    Ok((DetectedTable { bounds, grid }, leftovers))
}

fn lies_within(bounds: &Bounds, line: &Line) -> bool {
    let middle = (line.bounds.top + line.bounds.bottom) * HALF;
    middle > bounds.top && middle < bounds.bottom && line.bounds.horizontal_overlap(bounds) > 0.0
}

pub fn detect_tables(lines: Vec<Line>, rules: &[Bounds]) -> (Vec<DetectedTable>, Vec<Line>) {
    let (candidates, mut rest): (Vec<Line>, Vec<Line>) =
        lines.into_iter().partition(is_cell_candidate);
    let (runs, leftovers) = split_runs(group_rows(candidates));
    rest.extend(leftovers);
    let mut tables = Vec::new();
    for run in runs {
        match build_table(run, rules) {
            Ok((table, leftovers)) => {
                tables.push(table);
                rest.extend(leftovers);
            }
            Err(lines) => rest.extend(lines),
        }
    }
    for table in &mut tables {
        let (inside, outside): (Vec<Line>, Vec<Line>) = rest
            .into_iter()
            .partition(|line| lies_within(&table.bounds, line));
        rest = outside;
        if let Some(bounds) = union_bounds(inside.iter().map(|line| &line.bounds)) {
            table.bounds = table.bounds.union(&bounds);
            table.grid = None;
        }
    }
    rest.sort_by(|a, b| {
        a.bounds
            .top
            .total_cmp(&b.bounds.top)
            .then(a.bounds.x0.total_cmp(&b.bounds.x0))
    });
    (tables, rest)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::layout::Glyph;
    use crate::lines::group_lines;
    use crate::lines::tests::{BODY, word_glyphs};

    const LEFT: f32 = 50.0;
    const SECOND: f32 = 200.0;
    const THIRD: f32 = 300.0;
    const FOURTH: f32 = 400.0;
    const LEADING: f32 = 14.0;
    const TOP: f32 = 100.0;
    const RULE_HEIGHT: f32 = 0.8;

    fn baseline(row: u8) -> f32 {
        TOP + LEADING * f32::from(row)
    }

    fn row(cells: &[(&str, f32)], row: u8) -> Vec<Glyph> {
        cells
            .iter()
            .flat_map(|(text, x)| word_glyphs(text, *x, baseline(row), BODY))
            .collect()
    }

    fn lines(rows: Vec<Vec<Glyph>>) -> Vec<Line> {
        group_lines(&rows.into_iter().flatten().collect::<Vec<_>>())
    }

    fn rule(y: f32) -> Bounds {
        Bounds {
            x0: LEFT - 5.0,
            x1: THIRD + 40.0,
            top: y,
            bottom: y + RULE_HEIGHT,
        }
    }

    fn benchmark_rows() -> Vec<Vec<Glyph>> {
        vec![
            row(
                &[("Design", LEFT), ("Writes", SECOND), ("Latency", THIRD)],
                0,
            ),
            row(&[("Plain log", LEFT), ("410", SECOND), ("38.2", THIRD)], 1),
            row(&[("B-tree", LEFT), ("145", SECOND), ("0.09", THIRD)], 2),
        ]
    }

    fn texts(grid: &TableGrid) -> Vec<Vec<String>> {
        grid.rows
            .iter()
            .map(|row| row.iter().map(|cell| cell.text.clone()).collect())
            .collect()
    }

    fn line_texts(lines: &[Line]) -> Vec<String> {
        lines.iter().map(Line::text).collect()
    }

    #[test]
    fn aligned_rows_become_a_table_grid() {
        let (tables, rest) = detect_tables(lines(benchmark_rows()), &[]);
        assert_eq!(tables.len(), 1);
        assert_eq!(
            texts(tables[0].grid.as_ref().unwrap()),
            vec![
                vec!["Design", "Writes", "Latency"],
                vec!["Plain log", "410", "38.2"],
                vec!["B-tree", "145", "0.09"],
            ]
        );
        assert!(rest.is_empty());
    }

    #[test]
    fn table_bounds_cover_every_cell() {
        let (tables, _) = detect_tables(lines(benchmark_rows()), &[]);
        let bounds = tables[0].bounds;
        assert_eq!(bounds.x0, LEFT);
        assert!(bounds.top < baseline(0) && bounds.bottom > baseline(2));
        assert!(bounds.x1 > THIRD);
    }

    #[test]
    fn a_single_row_of_cells_is_not_a_table() {
        let (tables, rest) = detect_tables(
            lines(vec![row(&[("Design", LEFT), ("Writes", SECOND)], 0)]),
            &[],
        );
        assert!(tables.is_empty());
        assert_eq!(line_texts(&rest), vec!["Design", "Writes"]);
    }

    #[test]
    fn rows_too_far_apart_are_not_a_table() {
        let (tables, rest) = detect_tables(
            lines(vec![
                row(&[("Design", LEFT), ("Writes", SECOND)], 0),
                row(&[("Plain log", LEFT), ("410", SECOND)], 3),
            ]),
            &[],
        );
        assert!(tables.is_empty());
        assert_eq!(rest.len(), 4);
    }

    #[test]
    fn monospace_rows_are_code_not_tables() {
        let mut glyphs = benchmark_rows();
        for row in &mut glyphs {
            for glyph in row.iter_mut() {
                glyph.font.monospace = true;
            }
        }
        let (tables, rest) = detect_tables(lines(glyphs), &[]);
        assert!(tables.is_empty());
        assert_eq!(rest.len(), 9);
    }

    #[test]
    fn prose_lines_sharing_the_rows_stay_text() {
        let prose = "a long line of running prose in the other column of the page";
        let mut rows = benchmark_rows();
        for (index, glyphs) in rows.iter_mut().enumerate() {
            let index = u8::try_from(index).unwrap();
            glyphs.extend(word_glyphs(prose, FOURTH + 100.0, baseline(index), BODY));
        }
        let (tables, rest) = detect_tables(lines(rows), &[]);
        assert_eq!(texts(tables[0].grid.as_ref().unwrap())[0].len(), 3);
        assert_eq!(line_texts(&rest), vec![prose, prose, prose]);
    }

    #[test]
    fn a_stray_cell_beside_the_table_stays_text() {
        let mut rows = benchmark_rows();
        rows[1].extend(word_glyphs("end.", FOURTH + 200.0, baseline(1), BODY));
        let (tables, rest) = detect_tables(lines(rows), &[]);
        assert_eq!(texts(tables[0].grid.as_ref().unwrap())[1].len(), 3);
        assert_eq!(line_texts(&rest), vec!["end."]);
    }

    #[test]
    fn an_empty_cell_inside_the_table_keeps_its_column() {
        let rows = vec![
            row(
                &[("Design", LEFT), ("Writes", SECOND), ("Latency", THIRD)],
                0,
            ),
            row(&[("Plain log", LEFT), ("38.2", THIRD)], 1),
            row(&[("B-tree", LEFT), ("145", SECOND), ("0.09", THIRD)], 2),
        ];
        let (tables, _) = detect_tables(lines(rows), &[]);
        assert_eq!(
            texts(tables[0].grid.as_ref().unwrap())[1],
            vec!["Plain log", "", "38.2"]
        );
    }

    #[test]
    fn a_cell_spanning_two_columns_falls_back_to_an_image() {
        let mut rows = benchmark_rows();
        rows.push(row(
            &[("Merged cell covering both value columns", SECOND)],
            3,
        ));
        rows.push(row(&[("Hash", LEFT), ("395", SECOND), ("0.04", THIRD)], 4));
        let (tables, rest) = detect_tables(lines(rows), &[]);
        assert_eq!(tables.len(), 1);
        assert_eq!(tables[0].grid, None);
        assert!(tables[0].bounds.bottom > baseline(4));
        assert!(rest.is_empty());
    }

    #[test]
    fn a_wide_line_inside_the_table_falls_back_to_an_image() {
        let wide = "a single explanatory note that runs across every column of the table body";
        let mut rows = benchmark_rows();
        rows.insert(
            2,
            word_glyphs(wide, LEFT, baseline(1) + LEADING * 0.5, BODY),
        );
        rows.push(row(&[("Hash", LEFT), ("395", SECOND), ("0.04", THIRD)], 3));
        let (tables, rest) = detect_tables(lines(rows), &[]);
        assert_eq!(tables.len(), 1);
        assert_eq!(tables[0].grid, None);
        assert!(tables[0].bounds.x1 > THIRD + 50.0);
        assert!(rest.is_empty());
    }

    #[test]
    fn a_row_filling_less_than_half_the_columns_falls_back_to_an_image() {
        let rows = vec![
            row(
                &[
                    ("Design", LEFT),
                    ("Writes", SECOND),
                    ("Reads", THIRD),
                    ("Latency", FOURTH),
                ],
                0,
            ),
            row(
                &[
                    ("Plain", LEFT),
                    ("410", SECOND),
                    ("12", THIRD),
                    ("38.2", FOURTH),
                ],
                1,
            ),
            row(&[("log", LEFT)], 2),
            row(
                &[
                    ("B-tree", LEFT),
                    ("145", SECOND),
                    ("10", THIRD),
                    ("0.09", FOURTH),
                ],
                3,
            ),
        ];
        let (tables, _) = detect_tables(lines(rows), &[]);
        assert_eq!(tables.len(), 1);
        assert_eq!(tables[0].grid, None);
    }

    #[test]
    fn rows_above_an_interior_rule_are_header_rows() {
        let rules = [rule(baseline(0) + 3.0)];
        let (tables, _) = detect_tables(lines(benchmark_rows()), &rules);
        assert_eq!(tables[0].grid.as_ref().unwrap().header_rows, 1);
    }

    #[test]
    fn a_bold_first_row_is_a_header_without_rules() {
        let mut rows = benchmark_rows();
        for glyph in &mut rows[0] {
            glyph.font.bold = true;
        }
        let (tables, _) = detect_tables(lines(rows), &[]);
        assert_eq!(tables[0].grid.as_ref().unwrap().header_rows, 1);
    }

    #[test]
    fn a_plain_first_row_without_rules_is_not_a_header() {
        let (tables, _) = detect_tables(lines(benchmark_rows()), &[]);
        assert_eq!(tables[0].grid.as_ref().unwrap().header_rows, 0);
    }

    #[test]
    fn table_bounds_include_the_rules_around_it() {
        let top_rule = rule(baseline(0) - BODY * 1.5);
        let bottom_rule = rule(baseline(2) + BODY * 0.6);
        let (tables, _) = detect_tables(lines(benchmark_rows()), &[top_rule, bottom_rule]);
        assert_eq!(tables[0].bounds.top, top_rule.top);
        assert_eq!(tables[0].bounds.bottom, bottom_rule.bottom);
    }

    #[test]
    fn remaining_lines_keep_top_down_order() {
        let mut rows = vec![row(&[("Above the table.", LEFT)], 0)];
        rows.extend(benchmark_rows().into_iter().map(|glyphs| {
            glyphs
                .into_iter()
                .map(|glyph| Glyph {
                    baseline: glyph.baseline + LEADING * 2.0,
                    bounds: Bounds {
                        top: glyph.bounds.top + LEADING * 2.0,
                        bottom: glyph.bounds.bottom + LEADING * 2.0,
                        ..glyph.bounds
                    },
                    ..glyph
                })
                .collect()
        }));
        rows.push(row(&[("Below the table.", LEFT)], 8));
        let (tables, rest) = detect_tables(lines(rows), &[]);
        assert_eq!(tables.len(), 1);
        assert_eq!(
            line_texts(&rest),
            vec!["Above the table.", "Below the table."]
        );
    }
}
