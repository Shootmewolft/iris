#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::fs;

use iris_domain::document::BlockKind;
use iris_domain::library::ExtractedBlock;
use iris_domain::table::TableGrid;
use serde::Deserialize;

const GROUND_TRUTH_FILE: &str = "paragraphs.jsonl";
const TABLE_KIND: &str = "table";
const TABLE_DOCS: [&str; 2] = ["technical", "academic"];
const GROUND_TRUTH_ALIASES: [(&str, &str); 3] = [
    ("chapter", "heading"),
    ("abstract", "paragraph"),
    ("equation", "formula"),
];

#[derive(Deserialize)]
struct GroundTruthUnit {
    doc: String,
    kind: String,
    text: Option<String>,
    cells: Option<Vec<Vec<String>>>,
}

struct MatchReport {
    total: usize,
    text_matches: usize,
    kind_matches: usize,
    missing: Vec<String>,
}

fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn canonical_kind(kind: &str) -> &str {
    GROUND_TRUTH_ALIASES
        .iter()
        .find(|(alias, _)| *alias == kind)
        .map_or(kind, |(_, canonical)| canonical)
}

fn all_units(doc: &str) -> Vec<GroundTruthUnit> {
    let content = fs::read_to_string(common::phase0_dir().join(GROUND_TRUTH_FILE)).unwrap();
    content
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str::<GroundTruthUnit>(line).unwrap())
        .filter(|unit| unit.doc == doc)
        .collect()
}

fn ground_truth(doc: &str) -> Vec<GroundTruthUnit> {
    all_units(doc)
        .into_iter()
        .filter(|unit| unit.text.is_some())
        .collect()
}

fn expected_tables(doc: &str) -> Vec<Vec<Vec<String>>> {
    all_units(doc)
        .into_iter()
        .filter(|unit| unit.kind == TABLE_KIND)
        .filter_map(|unit| unit.cells)
        .collect()
}

fn cell_texts(grid: &TableGrid) -> Vec<Vec<String>> {
    grid.rows
        .iter()
        .map(|row| row.iter().map(|cell| cell.text.clone()).collect())
        .collect()
}

fn report(doc: &str, extracted: &[ExtractedBlock]) -> MatchReport {
    let units = ground_truth(doc);
    let mut report = MatchReport {
        total: units.len(),
        text_matches: 0,
        kind_matches: 0,
        missing: Vec::new(),
    };
    for unit in &units {
        let expected = normalize(unit.text.as_deref().unwrap_or_default());
        match extracted
            .iter()
            .find(|block| normalize(&block.text) == expected)
        {
            Some(block) => {
                report.text_matches += 1;
                if common::kind_name(block.kind) == canonical_kind(&unit.kind) {
                    report.kind_matches += 1;
                }
            }
            None => report.missing.push(expected),
        }
    }
    report
}

fn document_report(doc: &str) -> Option<MatchReport> {
    let source = common::source()?;
    let extracted: Vec<ExtractedBlock> = common::extract_document(&source, doc)
        .into_iter()
        .flatten()
        .collect();
    Some(report(doc, &extracted))
}

#[test]
fn prose_paragraph_texts_and_kinds_match_ground_truth() {
    let Some(report) = document_report("prose") else {
        return;
    };
    assert_eq!(report.missing, Vec::<String>::new());
    assert_eq!(report.text_matches, report.total);
    assert_eq!(report.kind_matches, report.total);
}

#[test]
fn ground_truth_match_rates_are_reported_for_every_fixture() {
    for doc in common::FIXTURE_DOCS {
        let Some(report) = document_report(doc) else {
            return;
        };
        println!(
            "{doc}: text {}/{} kind {}/{}",
            report.text_matches, report.total, report.kind_matches, report.total
        );
        for missing in &report.missing {
            println!("  missing: {missing}");
        }
        assert!(report.total > 0);
    }
}

#[test]
fn table_grids_match_ground_truth_cells() {
    let Some(source) = common::source() else {
        return;
    };
    for doc in TABLE_DOCS {
        let tables: Vec<Vec<Vec<String>>> = common::extract_document(&source, doc)
            .into_iter()
            .flatten()
            .filter(|block| block.kind == BlockKind::Table)
            .map(|block| cell_texts(&TableGrid::from_json(&block.text).unwrap()))
            .collect();
        assert_eq!(tables, expected_tables(doc), "{doc}");
    }
}

#[test]
fn table_grids_mark_the_header_row() {
    let Some(source) = common::source() else {
        return;
    };
    for doc in TABLE_DOCS {
        for block in common::extract_document(&source, doc)
            .into_iter()
            .flatten()
            .filter(|block| block.kind == BlockKind::Table)
        {
            assert_eq!(
                TableGrid::from_json(&block.text).unwrap().header_rows,
                1,
                "{doc}"
            );
        }
    }
}

#[test]
fn table_grid_json_is_what_serde_produces() {
    let Some(source) = common::source() else {
        return;
    };
    for block in common::extract_document(&source, "technical")
        .into_iter()
        .flatten()
        .filter(|block| block.kind == BlockKind::Table)
    {
        let grid: TableGrid = serde_json::from_str(&block.text).unwrap();
        assert_eq!(serde_json::to_string(&grid).unwrap(), block.text);
        assert_eq!(TableGrid::from_json(&block.text).unwrap(), grid);
    }
}
