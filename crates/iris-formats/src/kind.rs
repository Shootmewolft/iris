use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FormatKind {
    Docx,
    Epub,
    Odt,
    Markdown,
    Text,
    Html,
}

const EXTENSION_COUNT: usize = 9;

const EXTENSIONS: [(&str, FormatKind); EXTENSION_COUNT] = [
    ("docx", FormatKind::Docx),
    ("epub", FormatKind::Epub),
    ("odt", FormatKind::Odt),
    ("md", FormatKind::Markdown),
    ("markdown", FormatKind::Markdown),
    ("txt", FormatKind::Text),
    ("html", FormatKind::Html),
    ("htm", FormatKind::Html),
    ("xhtml", FormatKind::Html),
];

const fn extension_names() -> [&'static str; EXTENSION_COUNT] {
    let mut names = [""; EXTENSION_COUNT];
    let mut index = 0;
    while index < EXTENSION_COUNT {
        names[index] = EXTENSIONS[index].0;
        index += 1;
    }
    names
}

const EXTENSION_NAMES: [&str; EXTENSION_COUNT] = extension_names();

pub fn supported_extensions() -> &'static [&'static str] {
    &EXTENSION_NAMES
}

impl FormatKind {
    pub fn from_path(path: &Path) -> Option<Self> {
        let extension = path.extension()?.to_str()?.to_ascii_lowercase();
        EXTENSIONS
            .iter()
            .find(|(name, _)| *name == extension)
            .map(|(_, kind)| *kind)
    }

    pub fn round_trips(self) -> bool {
        matches!(self, FormatKind::Docx | FormatKind::Epub)
    }
}
