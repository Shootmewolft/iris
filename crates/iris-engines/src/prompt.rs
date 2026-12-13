use iris_domain::glossary::{GlossaryTerm, Rendering};
use iris_domain::language::LanguageCode;
use iris_domain::ports::{RequestKind, TranslateRequest};
use iris_domain::translation::PromptVersion;
use serde::Serialize;
use thiserror::Error;

pub const HYMT_PROMPT_VERSION: PromptVersion = PromptVersion(1);
pub const GENERIC_PROMPT_VERSION: PromptVersion = PromptVersion(1);

const SHARED_TOP_K: u32 = 20;
const HYMT_TEMPERATURE: f32 = 0.7;
const HYMT_TOP_P: f32 = 0.6;
const HYMT_REPEAT_PENALTY: f32 = 1.05;
const GENERIC_TEMPERATURE: f32 = 0.3;
const GENERIC_TOP_P: f32 = 0.8;

const SOURCE_LANG: &str = "source_lang";
const TARGET_LANG: &str = "target_lang";
const GLOSSARY: &str = "glossary";
const CONTEXT: &str = "context";
const TEXT: &str = "text";
const SOURCE_TEXT: &str = "source_text";
const TERM: &str = "term";
const TARGET: &str = "target";
const INSTRUCTION: &str = "instruction";
const PLACEHOLDER_OPEN: char = '{';
const PLACEHOLDER_CLOSE: char = '}';

const HYMT_DEFAULT: &str = "Translate the following text into {target_lang}. Note that you should only output the translated result without any additional explanation:\n\n{source_text}";
const HYMT_TABLE: &str = "Translate the following text into {target_lang}. The text is a JSON object of table cells: translate only its values, keep every key unchanged, and output only the JSON object without any additional explanation:\n\n{source_text}";
const HYMT_CONTEXT: &str = "[Background Information]\n{context}\n\nPlease translate the following text into {target_lang}, taking the provided background information into consideration.\n\n[Source Text]\n{source_text}";
const HYMT_TABLE_CONTEXT: &str = "[Background Information]\n{context}\n\nPlease translate the following text into {target_lang}, taking the provided background information into consideration. The text is a JSON object of table cells: translate only its values, keep every key unchanged, and output only the JSON object.\n\n[Source Text]\n{source_text}";
const HYMT_TERMS_HEADER: &str = "Reference the following translations:\n";
const HYMT_TERM_LINE: &str = "{term} translates to {target}\n";
const HYMT_TERMS_FOOTER: &str = "\n";
const WISH_SEPARATOR: &str = " ";
const HYMT_INSTRUCTION: &str =
    "Additionally, follow this request from the reader: {instruction}\n\n";

macro_rules! generic_header {
    () => {
        "You are a professional translator of technical books.\nTranslate from {source_lang} to {target_lang}, neutral academic register.\nRules:\n- Translate everything; do not summarize or omit.\n- Keep as-is: code, formulas, URLs, proper names.\n- Use this glossary: {glossary}\n- Return only the translation.\n"
    };
}
macro_rules! generic_context_line {
    () => {
        "Context (previous paragraph, already translated): {context}\n"
    };
}
const GENERIC_HEADER: &str = generic_header!();
const GENERIC_TABLE_RULE: &str = "- The text is a JSON object of table cells: translate only its values, keep every key unchanged, and return only the JSON object.\n";
const GENERIC_INSTRUCTION_RULE: &str = "- Follow this request from the reader: {instruction}\n";
const GENERIC_CONTEXT_LINE: &str = generic_context_line!();
const GENERIC_TEXT_LINE: &str = "Text: {text}";
const GENERIC_DEFAULT_INSTRUCTIONS: &str = concat!(generic_header!(), generic_context_line!());
const LINE_BREAK: char = '\n';
const INSTRUCTION_PLACEHOLDERS: [&str; 4] = [SOURCE_LANG, TARGET_LANG, GLOSSARY, CONTEXT];
const CUSTOM_VERSION_FLOOR: u32 = 1000;
const FNV_OFFSET_BASIS: u32 = 0x811c_9dc5;
const FNV_PRIME: u32 = 0x0100_0193;
const GENERIC_TERM: &str = "{term} = {target}";
const GENERIC_TERM_SEPARATOR: &str = "; ";
const GENERIC_NONE: &str = "none";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PromptProfile {
    HyMt,
    Generic,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sampling {
    pub temperature: f32,
    pub top_p: f32,
    pub top_k: u32,
    pub repeat_penalty: Option<f32>,
    pub disable_thinking: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PromptOverrides {
    pub instructions: Option<String>,
    pub temperature: Option<f32>,
    pub reader_request: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum InstructionsError {
    #[error("instructions are blank")]
    Blank,
    #[error("instructions lost the glossary placeholder")]
    MissingGlossary,
    #[error("instructions lost the context placeholder")]
    MissingContext,
    #[error("instructions use an unknown placeholder")]
    UnknownPlaceholder,
}

pub fn generic_default_instructions() -> &'static str {
    GENERIC_DEFAULT_INSTRUCTIONS
}

pub fn hymt_template() -> &'static str {
    HYMT_CONTEXT
}

pub fn validate_instructions(text: &str) -> Result<(), InstructionsError> {
    if text.trim().is_empty() {
        return Err(InstructionsError::Blank);
    }
    let placeholders = placeholders_in(text);
    if placeholders
        .iter()
        .any(|name| !INSTRUCTION_PLACEHOLDERS.contains(name))
    {
        return Err(InstructionsError::UnknownPlaceholder);
    }
    if !placeholders.contains(&GLOSSARY) {
        return Err(InstructionsError::MissingGlossary);
    }
    if !placeholders.contains(&CONTEXT) {
        return Err(InstructionsError::MissingContext);
    }
    Ok(())
}

fn placeholders_in(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find(PLACEHOLDER_OPEN) {
        let after_open = &rest[open + PLACEHOLDER_OPEN.len_utf8()..];
        let Some(close) = after_open.find(PLACEHOLDER_CLOSE) else {
            break;
        };
        found.push(&after_open[..close]);
        rest = &after_open[close + PLACEHOLDER_CLOSE.len_utf8()..];
    }
    found
}

fn custom_instructions(overrides: &PromptOverrides) -> Option<&str> {
    overrides
        .instructions
        .as_deref()
        .filter(|text| !text.trim().is_empty())
        .filter(|text| text.trim_end() != GENERIC_DEFAULT_INSTRUCTIONS.trim_end())
}

fn settings_request(overrides: &PromptOverrides) -> Option<&str> {
    overrides
        .reader_request
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
}

fn fnv1a(text: &str) -> u32 {
    text.bytes().fold(FNV_OFFSET_BASIS, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(FNV_PRIME)
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ChatRole {
    User,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub content: String,
}

impl PromptProfile {
    pub fn version(self) -> PromptVersion {
        match self {
            Self::HyMt => HYMT_PROMPT_VERSION,
            Self::Generic => GENERIC_PROMPT_VERSION,
        }
    }

    pub fn sampling(self) -> Sampling {
        match self {
            Self::HyMt => Sampling {
                temperature: HYMT_TEMPERATURE,
                top_p: HYMT_TOP_P,
                top_k: SHARED_TOP_K,
                repeat_penalty: Some(HYMT_REPEAT_PENALTY),
                disable_thinking: false,
            },
            Self::Generic => Sampling {
                temperature: GENERIC_TEMPERATURE,
                top_p: GENERIC_TOP_P,
                top_k: SHARED_TOP_K,
                repeat_penalty: None,
                disable_thinking: true,
            },
        }
    }

    pub fn messages(self, request: &TranslateRequest) -> Vec<ChatMessage> {
        self.messages_with(request, &PromptOverrides::default())
    }

    pub fn version_with(self, overrides: &PromptOverrides) -> PromptVersion {
        match (self, custom_instructions(overrides)) {
            (Self::Generic, Some(custom)) => {
                PromptVersion(fnv1a(custom.trim_end()).max(CUSTOM_VERSION_FLOOR))
            }
            (Self::HyMt, _) => settings_request(overrides).map_or(self.version(), |request| {
                PromptVersion(fnv1a(request).max(CUSTOM_VERSION_FLOOR))
            }),
            _ => self.version(),
        }
    }

    pub fn sampling_with(self, overrides: &PromptOverrides) -> Sampling {
        let sampling = self.sampling();
        Sampling {
            temperature: overrides.temperature.unwrap_or(sampling.temperature),
            ..sampling
        }
    }

    pub fn messages_with(
        self,
        request: &TranslateRequest,
        overrides: &PromptOverrides,
    ) -> Vec<ChatMessage> {
        let content = match self {
            Self::HyMt => hymt_prompt(request, settings_request(overrides)),
            Self::Generic => generic_prompt(request, custom_instructions(overrides)),
        };
        vec![ChatMessage {
            role: ChatRole::User,
            content,
        }]
    }
}

pub fn language_name(code: &LanguageCode) -> &str {
    match code.as_str() {
        "en" => "English",
        "es" => "Spanish",
        "pt" => "Portuguese",
        "fr" => "French",
        "de" => "German",
        "it" => "Italian",
        "nl" => "Dutch",
        "ru" => "Russian",
        "uk" => "Ukrainian",
        "pl" => "Polish",
        "ca" => "Catalan",
        "zh" => "Chinese",
        "ja" => "Japanese",
        "ko" => "Korean",
        "ar" => "Arabic",
        "hi" => "Hindi",
        "tr" => "Turkish",
        "sv" => "Swedish",
        "da" => "Danish",
        "fi" => "Finnish",
        "cs" => "Czech",
        "el" => "Greek",
        "he" => "Hebrew",
        "ro" => "Romanian",
        "hu" => "Hungarian",
        "vi" => "Vietnamese",
        "id" => "Indonesian",
        other => other,
    }
}

fn hymt_prompt(request: &TranslateRequest, settings_request: Option<&str>) -> String {
    let target_lang = language_name(&request.pair.target);
    let template = match (request.kind, meaningful_context(request)) {
        (RequestKind::Paragraph, None) => HYMT_DEFAULT,
        (RequestKind::TableJson, None) => HYMT_TABLE,
        (RequestKind::Paragraph, Some(_)) => HYMT_CONTEXT,
        (RequestKind::TableJson, Some(_)) => HYMT_TABLE_CONTEXT,
    };
    let instruction = render(
        template,
        &[
            (TARGET_LANG, target_lang),
            (CONTEXT, meaningful_context(request).unwrap_or_default()),
            (SOURCE_TEXT, &request.text),
        ],
    );
    let wishes: Vec<&str> = settings_request
        .into_iter()
        .chain(meaningful_instruction(request))
        .collect();
    let request_line = if wishes.is_empty() {
        String::new()
    } else {
        render(
            HYMT_INSTRUCTION,
            &[(INSTRUCTION, &wishes.join(WISH_SEPARATOR))],
        )
    };
    format!(
        "{}{request_line}{instruction}",
        hymt_terminology(&request.glossary)
    )
}

fn hymt_terminology(terms: &[GlossaryTerm]) -> String {
    if terms.is_empty() {
        return String::new();
    }
    let lines: String = terms
        .iter()
        .map(|term| {
            render(
                HYMT_TERM_LINE,
                &[(TERM, term.source()), (TARGET, term_target(term))],
            )
        })
        .collect();
    format!("{HYMT_TERMS_HEADER}{lines}{HYMT_TERMS_FOOTER}")
}

fn generic_prompt(request: &TranslateRequest, custom: Option<&str>) -> String {
    let glossary = generic_glossary(&request.glossary);
    let values = [
        (SOURCE_LANG, language_name(&request.pair.source)),
        (TARGET_LANG, language_name(&request.pair.target)),
        (GLOSSARY, glossary.as_str()),
        (CONTEXT, meaningful_context(request).unwrap_or(GENERIC_NONE)),
        (TEXT, request.text.as_str()),
    ];
    let table_rule = match request.kind {
        RequestKind::Paragraph => "",
        RequestKind::TableJson => GENERIC_TABLE_RULE,
    };
    let instruction_rule = meaningful_instruction(request)
        .map(|wish| render(GENERIC_INSTRUCTION_RULE, &[(INSTRUCTION, wish)]))
        .unwrap_or_default();
    let text_line = render(GENERIC_TEXT_LINE, &values);
    match custom {
        Some(custom) => {
            let mut instructions = render(custom, &values);
            if !instructions.ends_with(LINE_BREAK) {
                instructions.push(LINE_BREAK);
            }
            format!("{instructions}{table_rule}{instruction_rule}{text_line}")
        }
        None => format!(
            "{}{table_rule}{instruction_rule}{}{text_line}",
            render(GENERIC_HEADER, &values),
            render(GENERIC_CONTEXT_LINE, &values)
        ),
    }
}

fn generic_glossary(terms: &[GlossaryTerm]) -> String {
    if terms.is_empty() {
        return GENERIC_NONE.to_owned();
    }
    terms
        .iter()
        .map(|term| {
            render(
                GENERIC_TERM,
                &[(TERM, term.source()), (TARGET, term_target(term))],
            )
        })
        .collect::<Vec<_>>()
        .join(GENERIC_TERM_SEPARATOR)
}

fn term_target(term: &GlossaryTerm) -> &str {
    match term.rendering() {
        Rendering::Translate(target) => target,
        Rendering::KeepOriginal => term.source(),
    }
}

fn meaningful_context(request: &TranslateRequest) -> Option<&str> {
    request
        .context
        .as_deref()
        .map(str::trim)
        .filter(|context| !context.is_empty())
}

fn meaningful_instruction(request: &TranslateRequest) -> Option<&str> {
    request
        .instruction
        .as_deref()
        .map(str::trim)
        .filter(|instruction| !instruction.is_empty())
}

fn render(template: &str, values: &[(&str, &str)]) -> String {
    let mut rendered = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find(PLACEHOLDER_OPEN) {
        rendered.push_str(&rest[..open]);
        let after_open = &rest[open + PLACEHOLDER_OPEN.len_utf8()..];
        let value = after_open.find(PLACEHOLDER_CLOSE).and_then(|close| {
            values
                .iter()
                .find(|(name, _)| *name == &after_open[..close])
                .map(|(_, value)| (close, *value))
        });
        match value {
            Some((close, value)) => {
                rendered.push_str(value);
                rest = &after_open[close + PLACEHOLDER_CLOSE.len_utf8()..];
            }
            None => {
                rendered.push(PLACEHOLDER_OPEN);
                rest = after_open;
            }
        }
    }
    rendered.push_str(rest);
    rendered
}
