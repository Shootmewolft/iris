use std::collections::BTreeSet;

const LIGATURES: [(char, &str); 7] = [
    ('\u{fb00}', "ff"),
    ('\u{fb01}', "fi"),
    ('\u{fb02}', "fl"),
    ('\u{fb03}', "ffi"),
    ('\u{fb04}', "ffl"),
    ('\u{fb05}', "st"),
    ('\u{fb06}', "st"),
];
const LINE_END_HYPHENS: [char; 2] = ['-', '\u{2010}'];
const SOFT_HYPHEN: char = '\u{ad}';
const COMPOUND_SEPARATOR: char = '-';
const URL_MARKERS: [&str; 2] = ["://", "www."];
const URL_BREAK_ENDINGS: [char; 5] = ['.', '/', '-', '_', '?'];
const LINE_BREAK: char = '\n';
const SPACE: &str = " ";
const SPACED_ELLIPSIS: &str = ". . .";
const ELLIPSIS: &str = "\u{2026}";
const TIGHT_AFTER_ELLIPSIS: [char; 5] = [',', ';', ':', ')', '.'];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HyphenVocabulary {
    prefixes: BTreeSet<String>,
    suffixes: BTreeSet<String>,
    words: BTreeSet<String>,
}

impl HyphenVocabulary {
    pub fn from_texts<'a>(texts: impl Iterator<Item = &'a str>) -> Self {
        let mut vocabulary = Self::default();
        for token in texts.flat_map(str::split_whitespace) {
            let word = token.trim_matches(|ch: char| !ch.is_alphanumeric());
            if word.is_empty() {
                continue;
            }
            let lowered = word.to_lowercase();
            let parts: Vec<&str> = lowered.split(COMPOUND_SEPARATOR).collect();
            if parts.len() > 1 && parts.iter().all(|part| !part.is_empty()) {
                if let Some((_, head)) = parts.split_last() {
                    vocabulary
                        .prefixes
                        .extend(head.iter().map(|part| part.to_string()));
                }
                if let Some((_, tail)) = parts.split_first() {
                    vocabulary
                        .suffixes
                        .extend(tail.iter().map(|part| part.to_string()));
                }
            } else {
                vocabulary.words.insert(lowered);
            }
        }
        vocabulary
    }

    fn keeps_compound(&self, left: &str, right: &str) -> bool {
        let left = left.to_lowercase();
        let right = right.to_lowercase();
        let joined = format!("{left}{right}");
        !self.words.contains(&joined)
            && (self.prefixes.contains(&left) || self.suffixes.contains(&right))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Junction {
    Space,
    Tight,
    DropLastChar,
}

fn expand_ligatures(text: &str) -> String {
    let mut expanded = String::with_capacity(text.len());
    for ch in text.chars() {
        match LIGATURES.iter().find(|(ligature, _)| *ligature == ch) {
            Some((_, replacement)) => expanded.push_str(replacement),
            None => expanded.push(ch),
        }
    }
    expanded
}

fn last_word(text: &str) -> &str {
    text.rsplit(char::is_whitespace).next().unwrap_or_default()
}

fn first_word(text: &str) -> &str {
    let word = text.split(char::is_whitespace).next().unwrap_or_default();
    word.trim_end_matches(|ch: char| !ch.is_alphanumeric())
}

fn hyphen_junction(before: &str, next: &str, vocabulary: &HyphenVocabulary) -> Junction {
    let fragment = last_word(before);
    let left = fragment
        .char_indices()
        .last()
        .map_or(fragment, |(index, _)| &fragment[..index]);
    let left = left.trim_start_matches(|ch: char| !ch.is_alphanumeric());
    if !left.chars().any(char::is_alphabetic) {
        return Junction::Space;
    }
    let starts_lowercase = next.chars().next().is_some_and(char::is_lowercase);
    if !starts_lowercase {
        return Junction::Tight;
    }
    let compound_chain = left
        .chars()
        .any(|ch| ch == COMPOUND_SEPARATOR || ch.is_ascii_digit());
    if compound_chain || vocabulary.keeps_compound(left, first_word(next)) {
        Junction::Tight
    } else {
        Junction::DropLastChar
    }
}

fn is_url_break(before: &str, next: &str) -> bool {
    let fragment = last_word(before);
    URL_MARKERS.iter().any(|marker| fragment.contains(marker))
        && fragment.ends_with(URL_BREAK_ENDINGS)
        && next
            .chars()
            .next()
            .is_some_and(|ch| ch.is_lowercase() || ch.is_ascii_digit())
}

fn junction(before: &str, next: &str, vocabulary: &HyphenVocabulary) -> Junction {
    match before.chars().last() {
        Some(SOFT_HYPHEN) => Junction::DropLastChar,
        Some(last) if LINE_END_HYPHENS.contains(&last) => hyphen_junction(before, next, vocabulary),
        _ if is_url_break(before, next) => Junction::Tight,
        _ => Junction::Space,
    }
}

pub fn clean_prose(raw: &str, vocabulary: &HyphenVocabulary) -> String {
    let expanded = expand_ligatures(raw);
    let mut joined = String::with_capacity(expanded.len());
    for line in expanded.split(LINE_BREAK).map(str::trim) {
        if line.is_empty() {
            continue;
        }
        if joined.is_empty() {
            joined.push_str(line);
            continue;
        }
        match junction(&joined, line, vocabulary) {
            Junction::Space => joined.push_str(SPACE),
            Junction::Tight => {}
            Junction::DropLastChar => {
                joined.pop();
            }
        }
        joined.push_str(line);
    }
    let mut normalized = joined
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(SPACE)
        .replace(SPACED_ELLIPSIS, ELLIPSIS);
    for mark in TIGHT_AFTER_ELLIPSIS {
        normalized = normalized.replace(
            &format!("{ELLIPSIS}{SPACE}{mark}"),
            &format!("{ELLIPSIS}{mark}"),
        );
    }
    normalized
}

pub fn clean_code(raw: &str) -> String {
    let expanded = expand_ligatures(raw);
    let lines: Vec<&str> = expanded.split(LINE_BREAK).map(str::trim_end).collect();
    let first = lines.iter().position(|line| !line.is_empty());
    let last = lines.iter().rposition(|line| !line.is_empty());
    match (first, last) {
        (Some(first), Some(last)) => lines[first..=last].join("\n"),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prose(raw: &str) -> String {
        clean_prose(raw, &HyphenVocabulary::default())
    }

    #[test]
    fn line_break_hyphen_before_lowercase_is_removed() {
        assert_eq!(prose("informa-\ntion flows"), "information flows");
    }

    #[test]
    fn hyphen_before_uppercase_continuation_is_kept_without_space() {
        assert_eq!(prose("Y. Al-\nOnaizan"), "Y. Al-Onaizan");
    }

    #[test]
    fn compound_chain_keeps_its_hyphen_across_lines() {
        assert_eq!(
            prose("the 7-billion-\nparameter one"),
            "the 7-billion-parameter one"
        );
    }

    #[test]
    fn known_compound_suffix_keeps_its_hyphen() {
        let vocabulary = HyphenVocabulary::from_texts(["sentence-level work"].into_iter());
        assert_eq!(
            clean_prose("paragraph-\nlevel prompting", &vocabulary),
            "paragraph-level prompting"
        );
    }

    #[test]
    fn soft_hyphen_at_line_end_is_always_removed() {
        assert_eq!(prose("Pro\u{ad}\nFessional"), "ProFessional");
    }

    #[test]
    fn plain_line_breaks_become_single_spaces() {
        assert_eq!(
            prose("the ships,\nand  a\tshort note "),
            "the ships, and a short note"
        );
    }

    #[test]
    fn spaced_ellipsis_becomes_one_character() {
        assert_eq!(
            prose("p_1, . . . , p_n and . . ."),
            "p_1, \u{2026}, p_n and \u{2026}"
        );
    }

    #[test]
    fn ligatures_are_expanded() {
        assert_eq!(prose("ﬁne ﬂow oﬀ oﬃce baﬄe"), "fine flow off office baffle");
    }

    #[test]
    fn url_split_at_dot_rejoins_without_space() {
        assert_eq!(
            prose("lives at https://example.\norg/tiny-kv and"),
            "lives at https://example.org/tiny-kv and"
        );
    }

    #[test]
    fn url_at_sentence_end_keeps_space_before_capital() {
        assert_eq!(
            prose("see https://example.org.\nThen go"),
            "see https://example.org. Then go"
        );
    }

    #[test]
    fn code_keeps_line_breaks_and_indentation_but_trims_trailing_space() {
        assert_eq!(
            clean_code("\ndef put(k):  \n    return ﬁle\n\n"),
            "def put(k):\n    return file"
        );
    }

    #[test]
    fn code_keeps_inner_blank_lines() {
        assert_eq!(
            clean_code("import sys\n\nPATH = 1"),
            "import sys\n\nPATH = 1"
        );
    }
}
