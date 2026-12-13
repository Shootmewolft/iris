use iris_domain::document::{BlockKind, SkipPolicy, is_translatable_under};

const SNIPPET: &str = "fn main() { println!(\"hello\") }";
const EQUATION: &str = "E equals m times c squared";
const CITATION: &str = "[1] A. Author. Designing storage engines. 2019.";
const PROSE: &str = "Writes are fast.";
const LINK: &str = "https://example.org/storage-engines";

const SKIP_NOTHING: SkipPolicy = SkipPolicy {
    code: false,
    formula: false,
    reference: false,
    urls: false,
};

#[test]
fn default_policy_skips_code_formulas_and_references() {
    assert_eq!(
        SkipPolicy::default(),
        SkipPolicy {
            code: true,
            formula: true,
            reference: true,
            urls: true,
        }
    );
}

#[test]
fn skipped_code_is_not_translatable() {
    let policy = SkipPolicy {
        code: true,
        ..SKIP_NOTHING
    };
    assert!(!is_translatable_under(policy, BlockKind::Code, SNIPPET));
}

#[test]
fn code_is_translatable_when_not_skipped() {
    assert!(is_translatable_under(
        SKIP_NOTHING,
        BlockKind::Code,
        SNIPPET
    ));
}

#[test]
fn skipped_formula_is_not_translatable() {
    let policy = SkipPolicy {
        formula: true,
        ..SKIP_NOTHING
    };
    assert!(!is_translatable_under(policy, BlockKind::Formula, EQUATION));
}

#[test]
fn formula_is_translatable_when_not_skipped() {
    assert!(is_translatable_under(
        SKIP_NOTHING,
        BlockKind::Formula,
        EQUATION
    ));
}

#[test]
fn skipped_reference_is_not_translatable() {
    let policy = SkipPolicy {
        reference: true,
        ..SKIP_NOTHING
    };
    assert!(!is_translatable_under(
        policy,
        BlockKind::Reference,
        CITATION
    ));
}

#[test]
fn reference_is_translatable_when_not_skipped() {
    assert!(is_translatable_under(
        SKIP_NOTHING,
        BlockKind::Reference,
        CITATION
    ));
}

#[test]
fn figure_is_never_translatable() {
    assert!(!is_translatable_under(
        SKIP_NOTHING,
        BlockKind::Figure,
        PROSE
    ));
}

#[test]
fn prose_does_not_depend_on_the_skip_policy() {
    assert!(is_translatable_under(
        SkipPolicy::default(),
        BlockKind::Paragraph,
        PROSE
    ));
    assert!(is_translatable_under(
        SKIP_NOTHING,
        BlockKind::Paragraph,
        PROSE
    ));
}

#[test]
fn unskipped_code_without_words_is_not_translatable() {
    assert!(!is_translatable_under(
        SKIP_NOTHING,
        BlockKind::Code,
        "42 + 7"
    ));
}

#[test]
fn a_paragraph_of_only_links_stays_untranslated_while_links_are_skipped() {
    let policy = SkipPolicy {
        urls: true,
        ..SKIP_NOTHING
    };
    assert!(!is_translatable_under(policy, BlockKind::Paragraph, LINK));
    assert!(is_translatable_under(policy, BlockKind::Paragraph, PROSE));
}

#[test]
fn a_paragraph_of_only_links_is_translated_when_links_are_not_skipped() {
    assert!(is_translatable_under(
        SKIP_NOTHING,
        BlockKind::Paragraph,
        LINK
    ));
}
