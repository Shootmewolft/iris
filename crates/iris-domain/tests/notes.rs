#![allow(clippy::unwrap_used, clippy::expect_used)]

use iris_domain::notes::{Anchoring, Span, TextAnchor, TextSide, excerpt, quote_at, reanchor};

fn anchor(start: u32, end: u32, quote: &str) -> TextAnchor {
    TextAnchor {
        side: TextSide::Translation,
        span: Span { start, end },
        quote: quote.to_owned(),
    }
}

#[test]
fn anchor_stays_exact_when_the_quote_is_still_at_its_offsets() {
    let text = "El motor guarda los datos en disco.";

    assert_eq!(
        reanchor(&anchor(3, 8, "motor"), text),
        Anchoring::Exact(Span { start: 3, end: 8 })
    );
}

#[test]
fn anchor_moves_to_the_quote_when_retranslation_shifted_it() {
    let text = "Ahora el motor guarda los datos en disco.";

    assert_eq!(
        reanchor(&anchor(3, 8, "motor"), text),
        Anchoring::Moved(Span { start: 9, end: 14 })
    );
}

#[test]
fn anchor_moves_to_the_occurrence_nearest_to_its_old_offset() {
    let text = "motor y otro motor y un tercer motor";

    assert_eq!(
        reanchor(&anchor(14, 19, "motor"), text),
        Anchoring::Moved(Span { start: 13, end: 18 })
    );
}

#[test]
fn anchor_is_orphaned_when_the_quote_no_longer_appears() {
    let text = "La máquina guarda los datos en disco.";

    assert_eq!(reanchor(&anchor(3, 8, "motor"), text), Anchoring::Orphaned);
}

#[test]
fn anchor_with_offsets_beyond_the_text_is_found_by_quote() {
    assert_eq!(
        reanchor(&anchor(40, 45, "motor"), "un motor"),
        Anchoring::Moved(Span { start: 3, end: 8 })
    );
}

#[test]
fn anchor_with_an_empty_quote_is_orphaned() {
    assert_eq!(reanchor(&anchor(0, 0, ""), "texto"), Anchoring::Orphaned);
}

#[test]
fn offsets_count_characters_not_bytes() {
    let text = "Él añadió «índices» rápidos.";

    assert_eq!(
        quote_at(text, Span { start: 11, end: 18 }),
        Some("índices".to_owned())
    );
    assert_eq!(
        reanchor(&anchor(11, 18, "índices"), text),
        Anchoring::Exact(Span { start: 11, end: 18 })
    );
}

#[test]
fn quote_outside_the_text_is_none() {
    assert_eq!(quote_at("corto", Span { start: 2, end: 9 }), None);
    assert_eq!(quote_at("corto", Span { start: 3, end: 3 }), None);
}

#[test]
fn excerpt_keeps_short_text_whole() {
    assert_eq!(excerpt("Un párrafo breve.", 40), "Un párrafo breve.");
}

#[test]
fn excerpt_cuts_long_text_at_the_character_limit() {
    assert_eq!(excerpt("áéíóú áéíóú", 5), "áéíóú");
}
