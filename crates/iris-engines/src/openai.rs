use std::time::Duration;

use async_trait::async_trait;
use iris_domain::engine::{EngineDescriptor, EngineId, EngineKind, Tier};
use iris_domain::ports::{EngineError, TranslateRequest, TranslationEngine};
use iris_domain::translation::PromptVersion;
use reqwest::Client;
use serde::{Deserialize, Serialize};

use crate::http::{
    CHAT_COMPLETIONS_PATH, MODELS_PATH, checked_base_url, local_client, transport_error,
    with_api_key,
};
use crate::prompt::{ChatMessage, PromptOverrides, PromptProfile};

const THINK_OPEN: &str = "<think>";
const THINK_CLOSE: &str = "</think>";
const AVAILABILITY_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, PartialEq)]
pub struct OpenAiEngineConfig {
    pub id: EngineId,
    pub base_url: String,
    pub model: String,
    pub api_key: Option<String>,
    pub kind: EngineKind,
    pub tier: Option<Tier>,
    pub profile: PromptProfile,
    pub request_timeout: Duration,
    pub allow_lan: bool,
}

#[derive(Debug, Clone)]
pub struct OpenAiCompatibleEngine {
    descriptor: EngineDescriptor,
    base_url: String,
    model: String,
    api_key: Option<String>,
    profile: PromptProfile,
    overrides: PromptOverrides,
    client: Client,
}

#[derive(Debug, Serialize)]
struct ChatTemplateKwargs {
    enable_thinking: bool,
}

#[derive(Debug, Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: Vec<ChatMessage>,
    stream: bool,
    temperature: f32,
    top_p: f32,
    top_k: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    repeat_penalty: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    chat_template_kwargs: Option<ChatTemplateKwargs>,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: AssistantMessage,
}

#[derive(Debug, Deserialize)]
struct AssistantMessage {
    content: Option<String>,
}

impl OpenAiCompatibleEngine {
    pub fn new(config: OpenAiEngineConfig) -> Result<Self, EngineError> {
        let base_url = checked_base_url(&config.base_url, config.allow_lan)?;
        let client = local_client(config.request_timeout)?;
        Ok(Self {
            descriptor: EngineDescriptor::new(config.id, config.kind, config.tier),
            base_url,
            model: config.model,
            api_key: config.api_key,
            profile: config.profile,
            overrides: PromptOverrides::default(),
            client,
        })
    }

    #[must_use]
    pub fn with_overrides(self, overrides: PromptOverrides) -> Self {
        Self { overrides, ..self }
    }

    fn chat_request(&self, request: &TranslateRequest) -> ChatRequest<'_> {
        let sampling = self.profile.sampling_with(&self.overrides);
        ChatRequest {
            model: &self.model,
            messages: self.profile.messages_with(request, &self.overrides),
            stream: false,
            temperature: sampling.temperature,
            top_p: sampling.top_p,
            top_k: sampling.top_k,
            repeat_penalty: sampling.repeat_penalty,
            chat_template_kwargs: sampling.disable_thinking.then_some(ChatTemplateKwargs {
                enable_thinking: false,
            }),
        }
    }
}

#[async_trait]
impl TranslationEngine for OpenAiCompatibleEngine {
    fn descriptor(&self) -> &EngineDescriptor {
        &self.descriptor
    }

    fn prompt_version(&self) -> PromptVersion {
        self.profile.version_with(&self.overrides)
    }

    async fn is_available(&self) -> bool {
        let request = with_api_key(
            self.client
                .get(format!("{}{MODELS_PATH}", self.base_url))
                .timeout(AVAILABILITY_TIMEOUT),
            self.api_key.as_deref(),
        );
        request
            .send()
            .await
            .is_ok_and(|response| response.status().is_success())
    }

    async fn translate(&self, request: &TranslateRequest) -> Result<String, EngineError> {
        let url = format!("{}{CHAT_COMPLETIONS_PATH}", self.base_url);
        let http_request = with_api_key(
            self.client.post(url).json(&self.chat_request(request)),
            self.api_key.as_deref(),
        );
        let response = http_request
            .send()
            .await
            .map_err(|error| transport_error(&error))?;
        let status = response.status();
        if !status.is_success() {
            return Err(EngineError::Rejected {
                status: status.as_u16(),
            });
        }
        let body: ChatResponse = response.json().await.map_err(|error| {
            if error.is_timeout() {
                EngineError::Timeout
            } else {
                EngineError::InvalidResponse
            }
        })?;
        body.choices
            .into_iter()
            .next()
            .and_then(|choice| choice.message.content)
            .map(|content| strip_reasoning(&content))
            .ok_or(EngineError::InvalidResponse)
    }
}

fn strip_reasoning(raw: &str) -> String {
    let mut kept = String::with_capacity(raw.len());
    let mut rest = raw;
    loop {
        match (rest.find(THINK_OPEN), rest.find(THINK_CLOSE)) {
            (Some(open), Some(close)) if open < close => {
                kept.push_str(&rest[..open]);
                rest = &rest[close + THINK_CLOSE.len()..];
            }
            (_, Some(close)) => {
                kept.clear();
                rest = &rest[close + THINK_CLOSE.len()..];
            }
            (Some(open), None) => {
                kept.push_str(&rest[..open]);
                break;
            }
            (None, None) => {
                kept.push_str(rest);
                break;
            }
        }
    }
    kept.trim().to_owned()
}
