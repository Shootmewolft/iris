use serde::{Deserialize, Serialize};
use thiserror::Error;

const MIN_CODE_LEN: usize = 2;
const MAX_CODE_LEN: usize = 3;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum LanguageError {
    #[error("invalid language code")]
    InvalidCode,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct LanguageCode(String);

impl TryFrom<String> for LanguageCode {
    type Error = LanguageError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        Self::parse(&raw)
    }
}

impl From<LanguageCode> for String {
    fn from(code: LanguageCode) -> Self {
        code.0
    }
}

impl LanguageCode {
    pub fn parse(raw: &str) -> Result<Self, LanguageError> {
        let code = raw.trim().to_ascii_lowercase();
        let valid_length = (MIN_CODE_LEN..=MAX_CODE_LEN).contains(&code.len());
        if valid_length && code.chars().all(|c| c.is_ascii_lowercase()) {
            Ok(Self(code))
        } else {
            Err(LanguageError::InvalidCode)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LanguagePair {
    pub source: LanguageCode,
    pub target: LanguageCode,
}

impl LanguagePair {
    pub fn new(source: LanguageCode, target: LanguageCode) -> Self {
        Self { source, target }
    }
}

pub fn detect(text: &str) -> Option<LanguageCode> {
    whatlang::detect(text)
        .filter(whatlang::Info::is_reliable)
        .and_then(|info| iso_639_1(info.lang()))
        .and_then(|code| LanguageCode::parse(code).ok())
}

fn iso_639_1(lang: whatlang::Lang) -> Option<&'static str> {
    use whatlang::Lang;
    let code = match lang {
        Lang::Eng => "en",
        Lang::Spa => "es",
        Lang::Por => "pt",
        Lang::Fra => "fr",
        Lang::Deu => "de",
        Lang::Ita => "it",
        Lang::Nld => "nl",
        Lang::Rus => "ru",
        Lang::Ukr => "uk",
        Lang::Pol => "pl",
        Lang::Cat => "ca",
        Lang::Cmn => "zh",
        Lang::Jpn => "ja",
        Lang::Kor => "ko",
        Lang::Ara => "ar",
        Lang::Hin => "hi",
        Lang::Tur => "tr",
        Lang::Swe => "sv",
        Lang::Dan => "da",
        Lang::Fin => "fi",
        Lang::Ces => "cs",
        Lang::Ell => "el",
        Lang::Heb => "he",
        Lang::Ron => "ro",
        Lang::Hun => "hu",
        Lang::Vie => "vi",
        Lang::Ind => "id",
        _ => return None,
    };
    Some(code)
}
