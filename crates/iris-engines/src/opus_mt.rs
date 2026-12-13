use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use candle_core::{DType, Device, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::marian::{Config, MTModel};
use iris_domain::engine::{EngineDescriptor, EngineId, EngineIdError, EngineKind, Tier};
use iris_domain::language::LanguagePair;
use iris_domain::ports::{EngineError, TranslateRequest, TranslationEngine};
use iris_domain::translation::PromptVersion;
use thiserror::Error;
use tokenizers::Tokenizer;

pub const OPUS_MT_EN_ES_ENGINE_ID: &str = "iris:opus-mt-en-es";
pub const OPUS_MT_PROMPT_VERSION: PromptVersion = PromptVersion(1);
pub const SUPPORTED_SOURCE_LANG: &str = "en";
pub const SUPPORTED_TARGET_LANG: &str = "es";
pub const MODEL_FILE: &str = "model.safetensors";
pub const CONFIG_FILE: &str = "config.json";
pub const SOURCE_SPM_FILE: &str = "source.spm";
pub const TARGET_SPM_FILE: &str = "target.spm";
pub const VOCAB_FILE: &str = "vocab.json";
pub const REQUIRED_FILES: [&str; 5] = [
    MODEL_FILE,
    CONFIG_FILE,
    SOURCE_SPM_FILE,
    TARGET_SPM_FILE,
    VOCAB_FILE,
];

const MAX_DECODE_TOKENS: usize = 512;
const UNSUPPORTED_PAIR_STATUS: u16 = 422;
const SOURCE_TOO_LONG_STATUS: u16 = 413;
const SENTENCE_SEPARATOR: &str = " ";

#[derive(Debug, Error)]
pub enum OpusMtError {
    #[error("invalid engine id")]
    EngineId(#[from] EngineIdError),
    #[error("model file is missing or unreadable")]
    MissingModelFile,
    #[error("model configuration is invalid")]
    InvalidConfig,
    #[error("sentencepiece model is corrupt")]
    CorruptSentencePiece,
    #[error("vocabulary is invalid")]
    InvalidVocabulary,
    #[error("tokenizer failure: {0}")]
    Tokenizer(String),
    #[error("model failure: {0}")]
    Model(String),
    #[error("model lock is poisoned")]
    LockPoisoned,
    #[error("sentence is longer than the model accepts")]
    SourceTooLong,
}

impl From<OpusMtError> for EngineError {
    fn from(error: OpusMtError) -> Self {
        match error {
            OpusMtError::EngineId(_)
            | OpusMtError::MissingModelFile
            | OpusMtError::InvalidConfig
            | OpusMtError::CorruptSentencePiece
            | OpusMtError::InvalidVocabulary => EngineError::Unavailable,
            OpusMtError::SourceTooLong => EngineError::Rejected {
                status: SOURCE_TOO_LONG_STATUS,
            },
            OpusMtError::Tokenizer(_) | OpusMtError::Model(_) | OpusMtError::LockPoisoned => {
                EngineError::InvalidResponse
            }
        }
    }
}

impl From<candle_core::Error> for OpusMtError {
    fn from(error: candle_core::Error) -> Self {
        Self::Model(error.to_string())
    }
}

fn tokenizer_error(error: tokenizers::Error) -> OpusMtError {
    OpusMtError::Tokenizer(error.to_string())
}

const SENTENCE_TERMINATORS: [char; 3] = ['.', '!', '?'];
const ABBREVIATION_DOT: char = '.';
const CLOSING_MARKS: [char; 6] = ['"', '\'', ')', ']', '\u{201D}', '\u{2019}'];
const OPENING_MARKS: [char; 6] = ['"', '\'', '(', '[', '\u{201C}', '\u{2018}'];
const INITIAL_CHARS: usize = 2;
const ABBREVIATIONS: [&str; 22] = [
    "e.g.", "i.e.", "dr.", "mr.", "mrs.", "ms.", "prof.", "sr.", "jr.", "st.", "vs.", "cf.",
    "fig.", "figs.", "no.", "nos.", "vol.", "pp.", "approx.", "al.", "inc.", "ltd.",
];

pub fn supports(pair: &LanguagePair) -> bool {
    pair.source.as_str() == SUPPORTED_SOURCE_LANG && pair.target.as_str() == SUPPORTED_TARGET_LANG
}

pub fn split_sentences(text: &str) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut sentences = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for (index, word) in words.iter().enumerate() {
        current.push(word);
        let next = words.get(index + 1);
        if next.is_none_or(|next| ends_sentence(word) && starts_sentence(next)) {
            sentences.push(current.join(SENTENCE_SEPARATOR));
            current.clear();
        }
    }
    sentences
}

fn ends_sentence(word: &str) -> bool {
    let core = word.trim_end_matches(CLOSING_MARKS);
    if !core.ends_with(SENTENCE_TERMINATORS) {
        return false;
    }
    !core.ends_with(ABBREVIATION_DOT) || !(is_abbreviation(core) || is_initial(core))
}

fn is_abbreviation(word: &str) -> bool {
    let lowered = word.trim_start_matches(OPENING_MARKS).to_lowercase();
    ABBREVIATIONS.contains(&lowered.as_str())
}

fn is_initial(word: &str) -> bool {
    let core = word.trim_start_matches(OPENING_MARKS);
    core.chars().count() == INITIAL_CHARS && core.chars().next().is_some_and(char::is_uppercase)
}

fn starts_sentence(word: &str) -> bool {
    word.trim_start_matches(OPENING_MARKS)
        .chars()
        .next()
        .is_some_and(|first| first.is_uppercase() || first.is_ascii_digit())
}

struct MarianRuntime {
    config: Config,
    model: MTModel,
    source_tokenizer: Tokenizer,
    target_tokenizer: Tokenizer,
    device: Device,
}

impl MarianRuntime {
    fn load(model_dir: &Path) -> Result<Self, OpusMtError> {
        let config: Config = serde_json::from_slice(&read_model_file(model_dir, CONFIG_FILE)?)
            .map_err(|_| OpusMtError::InvalidConfig)?;
        let vocab = read_model_file(model_dir, VOCAB_FILE)?;
        let source_tokenizer =
            sentencepiece::tokenizer(&read_model_file(model_dir, SOURCE_SPM_FILE)?, &vocab)?;
        let target_tokenizer =
            sentencepiece::tokenizer(&read_model_file(model_dir, TARGET_SPM_FILE)?, &vocab)?;
        let device = Device::Cpu;
        let weights = VarBuilder::from_buffered_safetensors(
            read_model_file(model_dir, MODEL_FILE)?,
            DType::F32,
            &device,
        )?;
        let model = MTModel::new(&config, weights)?;
        Ok(Self {
            config,
            model,
            source_tokenizer,
            target_tokenizer,
            device,
        })
    }

    fn translate_sentence(&mut self, sentence: &str) -> Result<String, OpusMtError> {
        self.model.reset_kv_cache();
        let mut source_ids = self
            .source_tokenizer
            .encode(sentence, false)
            .map_err(tokenizer_error)?
            .get_ids()
            .to_vec();
        source_ids.push(self.config.eos_token_id);
        if source_ids.len() > self.config.max_position_embeddings {
            return Err(OpusMtError::SourceTooLong);
        }
        let source = Tensor::new(source_ids.as_slice(), &self.device)?.unsqueeze(0)?;
        let encoded = self.model.encoder().forward(&source, 0)?;
        let decode_limit =
            MAX_DECODE_TOKENS.min(self.config.max_position_embeddings.saturating_sub(1));
        let mut generated = vec![self.config.decoder_start_token_id];
        for _ in 0..decode_limit {
            let past_len = generated.len().saturating_sub(1);
            let input = Tensor::new(&generated[past_len..], &self.device)?.unsqueeze(0)?;
            let logits = self.model.decode(&input, &encoded, past_len)?.squeeze(0)?;
            let last = logits.get(logits.dim(0)?.saturating_sub(1))?;
            let token = self.best_token(&last)?;
            if token == self.config.eos_token_id || token == self.config.forced_eos_token_id {
                break;
            }
            generated.push(token);
        }
        self.target_tokenizer
            .decode(generated.get(1..).unwrap_or_default(), true)
            .map_err(tokenizer_error)
    }

    fn best_token(&self, logits: &Tensor) -> Result<u32, OpusMtError> {
        let mut scores: Vec<f32> = logits.to_vec1()?;
        let pad_index = usize::try_from(self.config.pad_token_id)
            .map_err(|error| OpusMtError::Model(error.to_string()))?;
        if let Some(pad_score) = scores.get_mut(pad_index) {
            *pad_score = f32::NEG_INFINITY;
        }
        let best = scores
            .iter()
            .enumerate()
            .max_by(|left, right| left.1.total_cmp(right.1))
            .map(|(index, _)| index)
            .ok_or_else(|| OpusMtError::Model(String::from("empty logits")))?;
        u32::try_from(best).map_err(|error| OpusMtError::Model(error.to_string()))
    }
}

fn read_model_file(model_dir: &Path, name: &str) -> Result<Vec<u8>, OpusMtError> {
    std::fs::read(model_dir.join(name)).map_err(|_| OpusMtError::MissingModelFile)
}

pub struct OpusMtEngine {
    descriptor: EngineDescriptor,
    model_dir: PathBuf,
    runtime: Arc<Mutex<Option<MarianRuntime>>>,
}

impl OpusMtEngine {
    pub fn new(model_dir: impl Into<PathBuf>) -> Result<Self, OpusMtError> {
        Ok(Self {
            descriptor: EngineDescriptor::new(
                EngineId::new(OPUS_MT_EN_ES_ENGINE_ID)?,
                EngineKind::Basic,
                Some(Tier::Basic),
            ),
            model_dir: model_dir.into(),
            runtime: Arc::new(Mutex::new(None)),
        })
    }

    fn has_model_files(&self) -> bool {
        REQUIRED_FILES
            .iter()
            .all(|name| self.model_dir.join(name).is_file())
    }
}

fn translate_blocking(
    runtime: &Mutex<Option<MarianRuntime>>,
    model_dir: &Path,
    sentences: &[String],
) -> Result<String, OpusMtError> {
    let mut guard = runtime.lock().map_err(|_| OpusMtError::LockPoisoned)?;
    if guard.is_none() {
        *guard = Some(MarianRuntime::load(model_dir)?);
    }
    let Some(loaded) = guard.as_mut() else {
        return Err(OpusMtError::MissingModelFile);
    };
    let translated = sentences
        .iter()
        .map(|sentence| loaded.translate_sentence(sentence))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(translated.join(SENTENCE_SEPARATOR))
}

#[async_trait]
impl TranslationEngine for OpusMtEngine {
    fn descriptor(&self) -> &EngineDescriptor {
        &self.descriptor
    }

    fn prompt_version(&self) -> PromptVersion {
        OPUS_MT_PROMPT_VERSION
    }

    async fn is_available(&self) -> bool {
        self.has_model_files()
    }

    async fn translate(&self, request: &TranslateRequest) -> Result<String, EngineError> {
        if !supports(&request.pair) {
            return Err(EngineError::Rejected {
                status: UNSUPPORTED_PAIR_STATUS,
            });
        }
        let sentences = split_sentences(&request.text);
        if sentences.is_empty() {
            return Ok(String::new());
        }
        let runtime = Arc::clone(&self.runtime);
        let model_dir = self.model_dir.clone();
        tokio::task::spawn_blocking(move || translate_blocking(&runtime, &model_dir, &sentences))
            .await
            .map_err(|_| EngineError::InvalidResponse)?
            .map_err(EngineError::from)
    }
}

mod sentencepiece {
    use super::*;

    use tokenizers::decoders::metaspace::Metaspace as MetaspaceDecoder;
    use tokenizers::models::unigram::Unigram;
    use tokenizers::normalizers::Precompiled;
    use tokenizers::pre_tokenizers::metaspace::{Metaspace, PrependScheme};
    use tokenizers::{AddedToken, DecoderWrapper, NormalizerWrapper, PreTokenizerWrapper};

    const METASPACE: char = '▁';
    const UNUSED_PIECE: &str = "<NIL>";
    const UNUSED_SCORE: f64 = -100.0;
    const SPECIAL_SCORE: f64 = 0.0;
    const UNKNOWN_TOKEN: &str = "<unk>";
    const SPECIAL_TOKENS: [&str; 3] = ["</s>", UNKNOWN_TOKEN, "<pad>"];

    const MODEL_PIECES_FIELD: u64 = 1;
    const MODEL_TRAINER_SPEC_FIELD: u64 = 2;
    const MODEL_NORMALIZER_SPEC_FIELD: u64 = 3;
    const PIECE_TEXT_FIELD: u64 = 1;
    const PIECE_SCORE_FIELD: u64 = 2;
    const TRAINER_BYTE_FALLBACK_FIELD: u64 = 35;
    const TRAINER_UNK_ID_FIELD: u64 = 40;
    const NORMALIZER_CHARSMAP_FIELD: u64 = 2;

    const WIRE_VARINT: u64 = 0;
    const WIRE_FIXED64: u64 = 1;
    const WIRE_LENGTH_DELIMITED: u64 = 2;
    const WIRE_FIXED32: u64 = 5;
    const WIRE_TYPE_BITS: u32 = 3;
    const WIRE_TYPE_MASK: u64 = 0b111;
    const FIXED64_LEN: usize = 8;
    const FIXED32_LEN: usize = 4;
    const VARINT_PAYLOAD_MASK: u8 = 0x7f;
    const VARINT_CONTINUATION: u8 = 0x80;
    const VARINT_SHIFT_STEP: u32 = 7;
    const VARINT_MAX_SHIFT: u32 = 64;

    struct Reader<'a> {
        buf: &'a [u8],
        pos: usize,
    }

    enum Value<'a> {
        Varint(u64),
        Fixed64,
        Bytes(&'a [u8]),
        Fixed32(u32),
    }

    impl<'a> Reader<'a> {
        fn new(buf: &'a [u8]) -> Self {
            Self { buf, pos: 0 }
        }

        fn is_empty(&self) -> bool {
            self.pos >= self.buf.len()
        }

        fn varint(&mut self) -> Result<u64, OpusMtError> {
            let mut value = 0u64;
            let mut shift = 0;
            loop {
                let byte = *self
                    .buf
                    .get(self.pos)
                    .ok_or(OpusMtError::CorruptSentencePiece)?;
                self.pos += 1;
                value |= u64::from(byte & VARINT_PAYLOAD_MASK) << shift;
                if byte & VARINT_CONTINUATION == 0 {
                    return Ok(value);
                }
                shift += VARINT_SHIFT_STEP;
                if shift >= VARINT_MAX_SHIFT {
                    return Err(OpusMtError::CorruptSentencePiece);
                }
            }
        }

        fn take(&mut self, len: usize) -> Result<&'a [u8], OpusMtError> {
            let end = self
                .pos
                .checked_add(len)
                .filter(|end| *end <= self.buf.len())
                .ok_or(OpusMtError::CorruptSentencePiece)?;
            let bytes = self
                .buf
                .get(self.pos..end)
                .ok_or(OpusMtError::CorruptSentencePiece)?;
            self.pos = end;
            Ok(bytes)
        }

        fn next_field(&mut self) -> Result<(u64, Value<'a>), OpusMtError> {
            let key = self.varint()?;
            let value = match key & WIRE_TYPE_MASK {
                WIRE_VARINT => Value::Varint(self.varint()?),
                WIRE_FIXED64 => {
                    self.take(FIXED64_LEN)?;
                    Value::Fixed64
                }
                WIRE_LENGTH_DELIMITED => {
                    let len = usize::try_from(self.varint()?)
                        .map_err(|_| OpusMtError::CorruptSentencePiece)?;
                    Value::Bytes(self.take(len)?)
                }
                WIRE_FIXED32 => {
                    let bytes: [u8; FIXED32_LEN] = self
                        .take(FIXED32_LEN)?
                        .try_into()
                        .map_err(|_| OpusMtError::CorruptSentencePiece)?;
                    Value::Fixed32(u32::from_le_bytes(bytes))
                }
                _ => return Err(OpusMtError::CorruptSentencePiece),
            };
            Ok((key >> WIRE_TYPE_BITS, value))
        }
    }

    #[derive(Default)]
    struct SentencePieceModel {
        pieces: Vec<(String, f64)>,
        unk_id: Option<u64>,
        byte_fallback: bool,
        precompiled_charsmap: Vec<u8>,
    }

    impl SentencePieceModel {
        fn parse(data: &[u8]) -> Result<Self, OpusMtError> {
            let mut model = Self::default();
            let mut reader = Reader::new(data);
            while !reader.is_empty() {
                match reader.next_field()? {
                    (MODEL_PIECES_FIELD, Value::Bytes(bytes)) => {
                        model.pieces.push(Self::piece(bytes)?);
                    }
                    (MODEL_TRAINER_SPEC_FIELD, Value::Bytes(bytes)) => {
                        model.read_trainer_spec(bytes)?;
                    }
                    (MODEL_NORMALIZER_SPEC_FIELD, Value::Bytes(bytes)) => {
                        model.read_normalizer_spec(bytes)?;
                    }
                    _ => {}
                }
            }
            if model.pieces.is_empty() {
                return Err(OpusMtError::CorruptSentencePiece);
            }
            Ok(model)
        }

        fn read_trainer_spec(&mut self, bytes: &[u8]) -> Result<(), OpusMtError> {
            let mut reader = Reader::new(bytes);
            while !reader.is_empty() {
                match reader.next_field()? {
                    (TRAINER_BYTE_FALLBACK_FIELD, Value::Varint(value)) => {
                        self.byte_fallback = value != 0;
                    }
                    (TRAINER_UNK_ID_FIELD, Value::Varint(value)) => self.unk_id = Some(value),
                    _ => {}
                }
            }
            Ok(())
        }

        fn read_normalizer_spec(&mut self, bytes: &[u8]) -> Result<(), OpusMtError> {
            let mut reader = Reader::new(bytes);
            while !reader.is_empty() {
                if let (NORMALIZER_CHARSMAP_FIELD, Value::Bytes(charsmap)) = reader.next_field()? {
                    self.precompiled_charsmap = charsmap.to_vec();
                }
            }
            Ok(())
        }

        fn piece(data: &[u8]) -> Result<(String, f64), OpusMtError> {
            let mut text = None;
            let mut score = 0f64;
            let mut reader = Reader::new(data);
            while !reader.is_empty() {
                match reader.next_field()? {
                    (PIECE_TEXT_FIELD, Value::Bytes(bytes)) => {
                        text = Some(
                            String::from_utf8(bytes.to_vec())
                                .map_err(|_| OpusMtError::CorruptSentencePiece)?,
                        );
                    }
                    (PIECE_SCORE_FIELD, Value::Fixed32(bits)) => {
                        score = f64::from(f32::from_bits(bits));
                    }
                    _ => {}
                }
            }
            text.map(|text| (text, score))
                .ok_or(OpusMtError::CorruptSentencePiece)
        }
    }

    pub(super) fn tokenizer(spm: &[u8], vocab: &[u8]) -> Result<Tokenizer, OpusMtError> {
        let spm = SentencePieceModel::parse(spm)?;
        let vocab: HashMap<String, usize> =
            serde_json::from_slice(vocab).map_err(|_| OpusMtError::InvalidVocabulary)?;
        let vocab_size = vocab
            .values()
            .max()
            .map(|max| max + 1)
            .ok_or(OpusMtError::InvalidVocabulary)?;

        let mut pieces = vec![(UNUSED_PIECE.to_owned(), UNUSED_SCORE); vocab_size];
        for (piece, score) in spm.pieces {
            if let Some(slot) = vocab.get(&piece).and_then(|index| pieces.get_mut(*index)) {
                *slot = (piece, score);
            }
        }
        let special_tokens: Vec<(&str, usize)> = SPECIAL_TOKENS
            .iter()
            .filter_map(|token| vocab.get(*token).map(|index| (*token, *index)))
            .collect();
        for (token, index) in &special_tokens {
            if let Some(slot) = pieces.get_mut(*index)
                && slot.0 == UNUSED_PIECE
            {
                *slot = ((*token).to_owned(), SPECIAL_SCORE);
            }
        }
        let unk_id = vocab
            .get(UNKNOWN_TOKEN)
            .copied()
            .or_else(|| {
                spm.unk_id
                    .and_then(|id| usize::try_from(id).ok())
                    .filter(|id| *id < vocab_size)
            })
            .ok_or(OpusMtError::InvalidVocabulary)?;

        let model = Unigram::from(pieces, Some(unk_id), spm.byte_fallback)
            .map_err(|error| OpusMtError::Tokenizer(error.to_string()))?;
        let normalizer = Precompiled::from(&spm.precompiled_charsmap)
            .map_err(|_| OpusMtError::CorruptSentencePiece)?;
        let mut tokenizer = Tokenizer::new(model);
        tokenizer
            .with_normalizer(Some(NormalizerWrapper::from(normalizer)))
            .map_err(tokenizer_error)?;
        tokenizer.with_pre_tokenizer(Some(PreTokenizerWrapper::from(Metaspace::new(
            METASPACE,
            PrependScheme::Always,
            true,
        ))));
        tokenizer.with_decoder(Some(DecoderWrapper::from(MetaspaceDecoder::new(
            METASPACE,
            PrependScheme::Always,
            true,
        ))));
        tokenizer
            .add_special_tokens(
                special_tokens
                    .into_iter()
                    .map(|(token, _)| AddedToken::from(token, true)),
            )
            .map_err(tokenizer_error)?;
        Ok(tokenizer)
    }
}
