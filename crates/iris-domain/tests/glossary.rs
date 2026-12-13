#![allow(clippy::unwrap_used, clippy::expect_used)]

use iris_domain::glossary::{GlossaryTerm, Rendering};

fn term(source: &str) -> GlossaryTerm {
    GlossaryTerm::new(source, Rendering::Translate("motor".to_owned())).unwrap()
}

#[test]
fn term_occurs_in_text_regardless_of_case() {
    assert!(term("storage engine").occurs_in("A Storage Engine keeps data."));
}

#[test]
fn term_does_not_occur_inside_a_longer_word() {
    assert!(!term("log").occurs_in("The catalog grows."));
}

#[test]
fn term_does_not_occur_in_unrelated_text() {
    assert!(!term("index").occurs_in("Every write is appended."));
}
