use std::cmp::Reverse;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::document::TextHash;
use crate::engine::{EngineId, Tier};
use crate::glossary::GlossaryHash;
use crate::language::LanguagePair;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PromptVersion(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Timestamp(pub i64);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CacheKey {
    pub text_hash: TextHash,
    pub pair: LanguagePair,
    pub engine_id: EngineId,
    pub prompt_version: PromptVersion,
    pub glossary_hash: GlossaryHash,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredTranslation {
    pub key: CacheKey,
    pub text: String,
    pub tier: Option<Tier>,
    pub created_at: Timestamp,
    pub duration_ms: u64,
}

impl StoredTranslation {
    pub fn provenance(&self) -> Provenance {
        Provenance {
            engine: self.key.engine_id.clone(),
            prompt_version: self.key.prompt_version,
            duration_ms: self.duration_ms,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provenance {
    pub engine: EngineId,
    pub prompt_version: PromptVersion,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserEdit {
    pub text: String,
    pub edited_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expectation {
    pub text_hash: TextHash,
    pub pair: LanguagePair,
    pub prompt_versions: BTreeMap<EngineId, PromptVersion>,
    pub glossary_hash: GlossaryHash,
    pub active_engine: Option<EngineId>,
}

impl Expectation {
    pub fn key_for(&self, engine_id: EngineId, prompt_version: PromptVersion) -> CacheKey {
        CacheKey {
            text_hash: self.text_hash,
            pair: self.pair.clone(),
            engine_id,
            prompt_version,
            glossary_hash: self.glossary_hash,
        }
    }

    fn concerns(&self, key: &CacheKey) -> bool {
        key.text_hash == self.text_hash && key.pair == self.pair
    }

    pub fn is_current(&self, key: &CacheKey) -> bool {
        self.concerns(key)
            && self
                .prompt_versions
                .get(&key.engine_id)
                .is_none_or(|version| *version == key.prompt_version)
            && key.glossary_hash == self.glossary_hash
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Display {
    UserEdit { text: String },
    Translated { text: String, engine: EngineId },
    Stale { text: String, engine: EngineId },
    Source,
}

pub fn select_display(
    expectation: &Expectation,
    edit: Option<&UserEdit>,
    translations: &[StoredTranslation],
) -> Display {
    if let Some(edit) = edit {
        return Display::UserEdit {
            text: edit.text.clone(),
        };
    }
    match winner(expectation, translations) {
        Some((translation, true)) => Display::Translated {
            text: translation.text.clone(),
            engine: translation.key.engine_id.clone(),
        },
        Some((translation, false)) => Display::Stale {
            text: translation.text.clone(),
            engine: translation.key.engine_id.clone(),
        },
        None => Display::Source,
    }
}

pub fn select_provenance(
    expectation: &Expectation,
    edit: Option<&UserEdit>,
    translations: &[StoredTranslation],
) -> Option<Provenance> {
    if edit.is_some() {
        return None;
    }
    winner(expectation, translations).map(|(translation, _)| translation.provenance())
}

fn winner<'a>(
    expectation: &Expectation,
    translations: &'a [StoredTranslation],
) -> Option<(&'a StoredTranslation, bool)> {
    let rank = |translation: &&StoredTranslation| {
        (
            expectation.active_engine.as_ref() == Some(&translation.key.engine_id),
            translation.tier,
            translation.created_at,
        )
    };
    let best = |current: bool| {
        translations
            .iter()
            .filter(|translation| expectation.concerns(&translation.key))
            .filter(|translation| expectation.is_current(&translation.key) == current)
            .min_by_key(|translation| Reverse(rank(translation)))
    };
    best(true)
        .map(|translation| (translation, true))
        .or_else(|| best(false).map(|translation| (translation, false)))
}

const MIN_LENGTH_RATIO: f64 = 0.4;
const SHORT_SOURCE_CHARS: usize = 24;

pub fn is_plausible(source: &str, output: &str, pair: &LanguagePair) -> bool {
    let output = output.trim();
    if output.is_empty() {
        return false;
    }
    let source_chars = source.trim().chars().count();
    let output_chars = output.chars().count();
    let long_enough = source_chars < SHORT_SOURCE_CHARS
        || output_chars as f64 >= source_chars as f64 * MIN_LENGTH_RATIO;
    long_enough && !still_in_source_language(output, pair)
}

fn still_in_source_language(output: &str, pair: &LanguagePair) -> bool {
    pair.source != pair.target && crate::language::detect(output).as_ref() == Some(&pair.source)
}
