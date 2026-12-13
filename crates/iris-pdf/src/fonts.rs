use crate::layout::FontTraits;

const MONOSPACE_NAME_MARKERS: [&str; 10] = [
    "mono",
    "courier",
    "consolas",
    "menlo",
    "typewriter",
    "cmtt",
    "sfmono",
    "inconsolata",
    "firacode",
    "lucidaconsole",
];

const BOLD_NAME_MARKERS: [&str; 6] = ["bold", "black", "heavy", "semibold", "demi", "cmbx"];

const ITALIC_NAME_MARKERS: [&str; 4] = ["italic", "oblique", "cmti", "cmmi"];

const MATH_NAME_MARKERS: [&str; 10] = [
    "math",
    "cmmi",
    "cmsy",
    "cmex",
    "msam",
    "msbm",
    "symbol",
    "stix",
    "cambria math",
    "esint",
];

const SUBSET_TAG_SEPARATOR: char = '+';

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FontFlags {
    pub fixed_pitch: bool,
    pub italic: bool,
    pub heavy_weight: bool,
}

pub fn font_traits(name: &str, flags: FontFlags) -> FontTraits {
    let base = name
        .split_once(SUBSET_TAG_SEPARATOR)
        .map_or(name, |(_, rest)| rest)
        .to_lowercase();
    let has = |markers: &[&str]| markers.iter().any(|marker| base.contains(marker));
    let math = has(&MATH_NAME_MARKERS);
    FontTraits {
        monospace: !math && (flags.fixed_pitch || has(&MONOSPACE_NAME_MARKERS)),
        bold: flags.heavy_weight || has(&BOLD_NAME_MARKERS),
        italic: flags.italic || has(&ITALIC_NAME_MARKERS),
        math,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latin_modern_mono_is_monospace() {
        let traits = font_traits("ABCDEF+LMMono10-Regular", FontFlags::default());
        assert!(traits.monospace);
        assert!(!traits.bold);
    }

    #[test]
    fn bold_name_marks_bold() {
        let traits = font_traits("XYZABC+LMRoman12-Bold", FontFlags::default());
        assert!(traits.bold);
        assert!(!traits.monospace);
    }

    #[test]
    fn heavy_weight_marks_bold_without_name_hint() {
        let flags = FontFlags {
            heavy_weight: true,
            ..FontFlags::default()
        };
        assert!(font_traits("Helvetica", flags).bold);
    }

    #[test]
    fn math_fonts_are_math_and_never_monospace() {
        let flags = FontFlags {
            fixed_pitch: true,
            ..FontFlags::default()
        };
        let traits = font_traits("QWERTY+LMMathItalic10-Regular", flags);
        assert!(traits.math);
        assert!(!traits.monospace);
    }

    #[test]
    fn regular_serif_has_no_traits() {
        assert_eq!(
            font_traits("ABCDEF+LMRoman10-Regular", FontFlags::default()),
            FontTraits::default()
        );
    }
}
