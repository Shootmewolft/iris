#![allow(clippy::unwrap_used, clippy::expect_used)]

use iris_domain::document::BlockKind;
use iris_domain::search::{SearchQuery, Snippet, fold, is_searchable, snippet};

#[test]
fn fold_ignores_case_and_accents() {
    assert_eq!(fold("Índice RÁPIDO Señal"), "indice rapido senal");
}

#[test]
fn fold_removes_combining_marks() {
    assert_eq!(fold("Cafe\u{301} na\u{308}ive"), "cafe naive");
}

#[test]
fn fold_collapses_whitespace() {
    assert_eq!(fold("  log \n\t  file "), "log file");
}

#[test]
fn query_shorter_than_the_minimum_is_rejected() {
    assert!(SearchQuery::parse(" a ").is_none());
}

#[test]
fn query_is_folded() {
    assert_eq!(SearchQuery::parse(" Índice ").unwrap().folded(), "indice");
}

#[test]
fn snippet_marks_the_match_regardless_of_accents() {
    let query = SearchQuery::parse("indice").unwrap();

    assert_eq!(
        snippet("Un Índice apunta al valor.", &query, 40),
        Some(Snippet {
            before: "Un ".to_owned(),
            matched: "Índice".to_owned(),
            after: " apunta al valor.".to_owned(),
            clipped_start: false,
            clipped_end: false,
        })
    );
}

#[test]
fn snippet_clips_long_context_on_both_sides() {
    let query = SearchQuery::parse("log").unwrap();

    assert_eq!(
        snippet(
            "Every write is appended to the log file on disk.",
            &query,
            6
        ),
        Some(Snippet {
            before: "o the ".to_owned(),
            matched: "log".to_owned(),
            after: " file ".to_owned(),
            clipped_start: true,
            clipped_end: true,
        })
    );
}

#[test]
fn snippet_is_none_without_a_match() {
    let query = SearchQuery::parse("index").unwrap();

    assert_eq!(snippet("Every write is appended.", &query, 20), None);
}

#[test]
fn snippet_matches_across_irregular_whitespace() {
    let query = SearchQuery::parse("log file").unwrap();

    let found = snippet("the log\n  file", &query, 4).unwrap();

    assert_eq!(found.matched, "log\n  file");
}

#[test]
fn prose_and_code_are_searchable() {
    assert!(is_searchable(BlockKind::Paragraph, "A log."));
    assert!(is_searchable(BlockKind::Code, "db_set 42"));
}

#[test]
fn tables_figures_and_blank_blocks_are_not_searchable() {
    assert!(!is_searchable(BlockKind::Table, "{\"rows\":[]}"));
    assert!(!is_searchable(BlockKind::Figure, "caption"));
    assert!(!is_searchable(BlockKind::Paragraph, "  "));
}
