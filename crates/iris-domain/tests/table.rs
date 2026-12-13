#![allow(clippy::unwrap_used)]

use iris_domain::document::{BlockKind, is_translatable};
use iris_domain::engine::{EngineDescriptor, EngineId, EngineKind, Tier};
use iris_domain::table::{
    CellId, TableCell, TableGrid, TableShapeError, apply_cell_translations, apply_table_response,
    cell_is_copied, table_plain_text, table_request_text, translatable_cells,
    translates_tables_cell_by_cell,
};

fn grid(header_rows: usize, rows: &[&[&str]]) -> TableGrid {
    TableGrid {
        header_rows,
        rows: rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|text| TableCell {
                        text: (*text).to_owned(),
                    })
                    .collect()
            })
            .collect(),
    }
}

fn benchmark() -> TableGrid {
    grid(
        1,
        &[
            &["Design", "Writes/s (k)"],
            &["Plain log", "410"],
            &["B-tree", "145"],
        ],
    )
}

fn texts(grid: &TableGrid) -> Vec<Vec<String>> {
    grid.rows
        .iter()
        .map(|row| row.iter().map(|cell| cell.text.clone()).collect())
        .collect()
}

#[test]
fn grid_serializes_to_compact_json() {
    assert_eq!(
        grid(1, &[&["a", "1"]]).to_json(),
        r#"{"header_rows":1,"rows":[[{"text":"a"},{"text":"1"}]]}"#
    );
}

#[test]
fn grid_round_trips_through_json_with_escaped_text() {
    let original = grid(
        0,
        &[&[
            "say \"hi\"",
            "back\\slash",
            "tab\tand\nline",
            "\u{1}",
            "señal ✓",
        ]],
    );
    assert_eq!(TableGrid::from_json(&original.to_json()).unwrap(), original);
}

#[test]
fn grid_json_accepts_whitespace_and_unicode_escapes() {
    let parsed = TableGrid::from_json(
        "{ \"rows\" : [ [ { \"text\" : \"caf\\u00e9 \\ud83d\\ude00\" } ] ] , \"header_rows\" : 0 }",
    )
    .unwrap();
    assert_eq!(parsed, grid(0, &[&["café 😀"]]));
}

#[test]
fn malformed_grid_json_is_rejected() {
    assert!(TableGrid::from_json("not json").is_err());
    assert!(TableGrid::from_json(r#"{"header_rows":1}"#).is_err());
    assert!(TableGrid::from_json(r#"{"header_rows":1,"rows":[[{"text":1}]]}"#).is_err());
    assert!(TableGrid::from_json(r#"{"header_rows":1,"rows":[]} trailing"#).is_err());
}

#[test]
fn numeric_cells_are_copied() {
    for text in [
        "410",
        "38.2",
        "1,912",
        "45%",
        "$1,200",
        "2024-01-05",
        "(1)",
        "—",
    ] {
        assert!(cell_is_copied(text), "{text}");
    }
}

#[test]
fn numbers_with_short_units_are_copied() {
    for text in ["12 ms", "5GB", "10k", "3.0x"] {
        assert!(cell_is_copied(text), "{text}");
    }
}

#[test]
fn url_cells_are_copied() {
    assert!(cell_is_copied("https://example.org/tiny-kv"));
    assert!(cell_is_copied("www.example.org"));
}

#[test]
fn code_like_cells_are_copied() {
    for text in [
        "std::io::Result",
        "kv.data",
        "get(key)",
        "snake_case",
        "Vec<u8>",
    ] {
        assert!(cell_is_copied(text), "{text}");
    }
}

#[test]
fn formula_like_cells_are_copied() {
    for text in ["a + b = c", "x^2", "P+C+G", "n ≤ 10"] {
        assert!(cell_is_copied(text), "{text}");
    }
}

#[test]
fn empty_cells_are_copied() {
    assert!(cell_is_copied(""));
    assert!(cell_is_copied("   "));
}

#[test]
fn cells_with_words_are_translated() {
    for text in [
        "Plain log",
        "Read latency (ms)",
        "Log + in-memory map",
        "P+C+full glossary",
        "Writes/s (k)",
    ] {
        assert!(!cell_is_copied(text), "{text}");
    }
}

#[test]
fn translatable_cells_skip_copied_cells_in_row_major_order() {
    let cells = translatable_cells(&benchmark());
    assert_eq!(
        cells,
        vec![
            (CellId { row: 0, column: 0 }, "Design".to_owned()),
            (CellId { row: 0, column: 1 }, "Writes/s (k)".to_owned()),
            (CellId { row: 1, column: 0 }, "Plain log".to_owned()),
            (CellId { row: 2, column: 0 }, "B-tree".to_owned()),
        ]
    );
}

#[test]
fn cell_ids_are_one_based_row_and_column_labels() {
    let id = CellId { row: 0, column: 2 };
    assert_eq!(id.label(), "r1c3");
    assert_eq!(CellId::parse("r1c3"), Some(id));
    assert_eq!(CellId::parse("R1C3"), Some(id));
    assert_eq!(CellId::parse("r0c1"), None);
    assert_eq!(CellId::parse("row1"), None);
}

#[test]
fn request_is_a_json_object_of_translatable_cells_one_per_line() {
    assert_eq!(
        table_request_text(&benchmark()),
        "{\n\"r1c1\": \"Design\",\n\"r1c2\": \"Writes/s (k)\",\n\"r2c1\": \"Plain log\",\n\"r3c1\": \"B-tree\"\n}"
    );
}

#[test]
fn request_for_a_table_without_translatable_cells_is_an_empty_object() {
    assert_eq!(table_request_text(&grid(0, &[&["1", "2"]])), "{}");
}

#[test]
fn response_fills_translated_cells_and_keeps_copied_cells() {
    let response = "{\"r1c1\": \"Diseño\", \"r1c2\": \"Escrituras/s (k)\", \"r2c1\": \"Log simple\", \"r3c1\": \"Árbol B\"}";
    let translated = apply_table_response(&benchmark(), response).unwrap();
    assert_eq!(
        texts(&translated),
        vec![
            vec!["Diseño", "Escrituras/s (k)"],
            vec!["Log simple", "410"],
            vec!["Árbol B", "145"],
        ]
    );
    assert_eq!(translated.header_rows, 1);
}

#[test]
fn response_tolerates_whitespace_and_code_fences() {
    let response = "\n  ```json\n{\n  \"r3c1\": \"Árbol B\",\n  \"r2c1\": \"Log simple\",\n  \"r1c2\": \"Escrituras/s (k)\",\n  \"r1c1\": \"Diseño\"\n}\n```  \n";
    let translated = apply_table_response(&benchmark(), response).unwrap();
    assert_eq!(translated.rows[0][0].text, "Diseño");
    assert_eq!(translated.rows[2][0].text, "Árbol B");
}

#[test]
fn response_missing_a_cell_is_a_shape_mismatch() {
    let response = r#"{"r1c1": "Diseño", "r1c2": "Escrituras/s (k)", "r2c1": "Log simple"}"#;
    assert_eq!(
        apply_table_response(&benchmark(), response),
        Err(TableShapeError::MissingCell(CellId { row: 2, column: 0 }))
    );
}

#[test]
fn response_with_an_unexpected_cell_is_a_shape_mismatch() {
    let response = r#"{"r1c1": "Diseño", "r1c2": "E", "r2c1": "L", "r3c1": "Á", "r2c2": "410"}"#;
    assert_eq!(
        apply_table_response(&benchmark(), response),
        Err(TableShapeError::UnexpectedCell("r2c2".to_owned()))
    );
}

#[test]
fn response_with_an_unknown_id_is_a_shape_mismatch() {
    let response = r#"{"r1c1": "Diseño", "r1c2": "E", "r2c1": "L", "r3c1": "Á", "note": "x"}"#;
    assert_eq!(
        apply_table_response(&benchmark(), response),
        Err(TableShapeError::UnexpectedCell("note".to_owned()))
    );
}

#[test]
fn response_with_a_duplicate_cell_is_a_shape_mismatch() {
    let response = r#"{"r1c1": "Diseño", "r1c1": "Otro", "r1c2": "E", "r2c1": "L", "r3c1": "Á"}"#;
    assert_eq!(
        apply_table_response(&benchmark(), response),
        Err(TableShapeError::DuplicateCell(CellId { row: 0, column: 0 }))
    );
}

#[test]
fn response_with_an_empty_translation_is_a_shape_mismatch() {
    let response = r#"{"r1c1": "  ", "r1c2": "E", "r2c1": "L", "r3c1": "Á"}"#;
    assert_eq!(
        apply_table_response(&benchmark(), response),
        Err(TableShapeError::EmptyCell(CellId { row: 0, column: 0 }))
    );
}

#[test]
fn response_that_is_not_a_json_object_is_a_shape_mismatch() {
    assert_eq!(
        apply_table_response(&benchmark(), "r1c1: Diseño\nr1c2: E"),
        Err(TableShapeError::Unparsable)
    );
}

#[test]
fn cell_by_cell_translations_fill_the_grid() {
    let translations = vec![
        (CellId { row: 0, column: 0 }, "Diseño".to_owned()),
        (CellId { row: 0, column: 1 }, "Escrituras/s (k)".to_owned()),
        (CellId { row: 1, column: 0 }, "Log simple".to_owned()),
        (CellId { row: 2, column: 0 }, "Árbol B".to_owned()),
    ];
    let translated = apply_cell_translations(&benchmark(), translations).unwrap();
    assert_eq!(translated.rows[1][1].text, "410");
    assert_eq!(translated.rows[2][0].text, "Árbol B");
}

#[test]
fn plain_text_joins_cells_with_tabs_and_rows_with_line_breaks() {
    assert_eq!(
        table_plain_text(&benchmark()),
        "Design\tWrites/s (k)\nPlain log\t410\nB-tree\t145"
    );
}

#[test]
fn table_with_a_translatable_cell_is_translatable() {
    assert!(is_translatable(BlockKind::Table, &benchmark().to_json()));
}

#[test]
fn table_with_only_copied_cells_is_not_translatable() {
    let numbers = grid(0, &[&["410", "38.2"], &["https://example.org", "x^2"]]);
    assert!(!is_translatable(BlockKind::Table, &numbers.to_json()));
}

#[test]
fn table_block_without_a_valid_grid_is_not_translatable() {
    assert!(!is_translatable(BlockKind::Table, "Plain log 410"));
}

fn engine(kind: EngineKind, tier: Option<Tier>) -> EngineDescriptor {
    EngineDescriptor::new(EngineId::new("iris:engine").unwrap(), kind, tier)
}

#[test]
fn basic_engines_translate_tables_cell_by_cell() {
    assert!(translates_tables_cell_by_cell(&engine(
        EngineKind::Basic,
        Some(Tier::Basic)
    )));
}

#[test]
fn engines_of_basic_tier_translate_tables_cell_by_cell() {
    assert!(translates_tables_cell_by_cell(&engine(
        EngineKind::External,
        Some(Tier::Basic)
    )));
}

#[test]
fn language_models_translate_the_whole_table_at_once() {
    assert!(!translates_tables_cell_by_cell(&engine(
        EngineKind::Sidecar,
        Some(Tier::High)
    )));
    assert!(!translates_tables_cell_by_cell(&engine(
        EngineKind::External,
        None
    )));
}
