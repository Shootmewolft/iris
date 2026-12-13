use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use iris_domain::language::LanguageCode;
use iris_domain::library::RenderedPage;
use iris_domain::ocr::{ImageSize, OcrLine, OcrPage, OcrWord, PixelRect};
use iris_domain::ports::{OcrEngine, OcrError};

pub const TESSERACT_PROGRAM: &str = "tesseract";
pub const TESSERACT_FALLBACK_LANGUAGE: &str = "eng";

const LIST_LANGUAGES_ARG: &str = "--list-langs";
const LANGUAGE_JOINER: &str = "+";
const STDIN_ARG: &str = "stdin";
const STDOUT_ARG: &str = "stdout";
const LANGUAGE_FLAG: &str = "-l";
const TSV_CONFIG: &str = "tsv";
const COLUMN_SEPARATOR: char = '\t';
const WORD_LEVEL: u32 = 5;
const MISSING_CONFIDENCE: f32 = -1.0;
const FULL_CONFIDENCE_PERCENT: f32 = 100.0;
const LANGUAGE_LIST_HEADING_LINES: usize = 1;

const LEVEL_COLUMN: usize = 0;
const BLOCK_COLUMN: usize = 2;
const PARAGRAPH_COLUMN: usize = 3;
const LINE_COLUMN: usize = 4;
const LEFT_COLUMN: usize = 6;
const TOP_COLUMN: usize = 7;
const WIDTH_COLUMN: usize = 8;
const HEIGHT_COLUMN: usize = 9;
const CONFIDENCE_COLUMN: usize = 10;
const TEXT_COLUMN: usize = 11;

const LANGUAGE_CODES: &[(&str, &str)] = &[
    ("ar", "ara"),
    ("bg", "bul"),
    ("ca", "cat"),
    ("cs", "ces"),
    ("da", "dan"),
    ("de", "deu"),
    ("el", "ell"),
    ("en", "eng"),
    ("es", "spa"),
    ("et", "est"),
    ("eu", "eus"),
    ("fa", "fas"),
    ("fi", "fin"),
    ("fr", "fra"),
    ("gl", "glg"),
    ("he", "heb"),
    ("hi", "hin"),
    ("hr", "hrv"),
    ("hu", "hun"),
    ("id", "ind"),
    ("it", "ita"),
    ("ja", "jpn"),
    ("ko", "kor"),
    ("lt", "lit"),
    ("lv", "lav"),
    ("nb", "nor"),
    ("nl", "nld"),
    ("no", "nor"),
    ("pl", "pol"),
    ("pt", "por"),
    ("ro", "ron"),
    ("ru", "rus"),
    ("sk", "slk"),
    ("sl", "slv"),
    ("sr", "srp"),
    ("sv", "swe"),
    ("th", "tha"),
    ("tr", "tur"),
    ("uk", "ukr"),
    ("vi", "vie"),
    ("zh", "chi_sim"),
];

pub struct TesseractEngine {
    program: PathBuf,
    languages: OnceLock<Option<Vec<String>>>,
}

impl TesseractEngine {
    pub fn new(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
            languages: OnceLock::new(),
        }
    }

    fn languages(&self) -> Option<&[String]> {
        self.languages
            .get_or_init(|| self.list_languages())
            .as_deref()
    }

    fn list_languages(&self) -> Option<Vec<String>> {
        let output = Command::new(&self.program)
            .arg(LIST_LANGUAGES_ARG)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        output
            .status
            .success()
            .then(|| parse_language_list(&String::from_utf8_lossy(&output.stdout)))
    }

    fn run(&self, png: &[u8], language: &str) -> Result<String, OcrError> {
        let mut child = Command::new(&self.program)
            .args([STDIN_ARG, STDOUT_ARG, LANGUAGE_FLAG, language, TSV_CONFIG])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| OcrError::ModelsMissing)?;
        let written = child
            .stdin
            .take()
            .map(|mut stdin| stdin.write_all(png))
            .transpose();
        let output = child
            .wait_with_output()
            .map_err(|_| OcrError::Recognition)?;
        if written.is_err() || !output.status.success() {
            return Err(OcrError::Recognition);
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }
}

impl OcrEngine for TesseractEngine {
    fn kind(&self) -> iris_domain::ocr::OcrEngineKind {
        iris_domain::ocr::OcrEngineKind::Tesseract
    }

    fn is_available(&self) -> bool {
        self.languages().is_some()
    }

    fn recognize(
        &self,
        page: &RenderedPage,
        language: Option<&LanguageCode>,
    ) -> Result<OcrPage, OcrError> {
        let installed = self.languages().ok_or(OcrError::ModelsMissing)?;
        let tsv = self.run(&page.png, &tesseract_language(language, installed))?;
        Ok(OcrPage {
            image: ImageSize {
                width_px: page.width_px,
                height_px: page.height_px,
            },
            lines: parse_tsv(&tsv),
        })
    }
}

pub fn tesseract_language(language: Option<&LanguageCode>, installed: &[String]) -> String {
    let is_installed = |tesseract: &&str| installed.iter().any(|name| name == tesseract);
    let chosen: Vec<&str> = match language {
        Some(language) => LANGUAGE_CODES
            .iter()
            .find(|(iso, _)| *iso == language.as_str())
            .map(|(_, tesseract)| *tesseract)
            .filter(is_installed)
            .into_iter()
            .collect(),
        None => {
            let mut readable: Vec<&str> = LANGUAGE_CODES
                .iter()
                .map(|(_, tesseract)| *tesseract)
                .filter(is_installed)
                .collect();
            readable.sort_unstable();
            readable.dedup();
            readable
        }
    };
    if chosen.is_empty() {
        TESSERACT_FALLBACK_LANGUAGE.to_owned()
    } else {
        chosen.join(LANGUAGE_JOINER)
    }
}

pub fn parse_language_list(output: &str) -> Vec<String> {
    output
        .lines()
        .skip(LANGUAGE_LIST_HEADING_LINES)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

pub fn parse_tsv(tsv: &str) -> Vec<OcrLine> {
    let mut lines: Vec<OcrLine> = Vec::new();
    let mut current: Option<LineKey> = None;
    for row in tsv.lines().filter_map(WordRow::parse) {
        match lines.last_mut() {
            Some(line) if current == Some(row.key) => line.words.push(row.word),
            _ => lines.push(OcrLine {
                words: vec![row.word],
            }),
        }
        current = Some(row.key);
    }
    lines
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LineKey {
    block: u32,
    paragraph: u32,
    line: u32,
}

struct WordRow {
    key: LineKey,
    word: OcrWord,
}

impl WordRow {
    fn parse(row: &str) -> Option<WordRow> {
        let columns: Vec<&str> = row.split(COLUMN_SEPARATOR).collect();
        let integer = |index: usize| columns.get(index)?.trim().parse::<u32>().ok();
        let float = |index: usize| columns.get(index)?.trim().parse::<f32>().ok();
        if integer(LEVEL_COLUMN)? != WORD_LEVEL {
            return None;
        }
        let confidence = float(CONFIDENCE_COLUMN)?;
        let text = columns.get(TEXT_COLUMN)?.trim();
        if confidence <= MISSING_CONFIDENCE || text.is_empty() {
            return None;
        }
        Some(WordRow {
            key: LineKey {
                block: integer(BLOCK_COLUMN)?,
                paragraph: integer(PARAGRAPH_COLUMN)?,
                line: integer(LINE_COLUMN)?,
            },
            word: OcrWord {
                text: text.to_owned(),
                bounds: PixelRect {
                    x: float(LEFT_COLUMN)?,
                    y: float(TOP_COLUMN)?,
                    width: float(WIDTH_COLUMN)?,
                    height: float(HEIGHT_COLUMN)?,
                },
                confidence: (confidence / FULL_CONFIDENCE_PERCENT).clamp(0.0, 1.0),
            },
        })
    }
}
