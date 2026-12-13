#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::net::TcpListener;
use std::time::Duration;

use iris_domain::engine::{EngineId, EngineKind, Tier};
use iris_domain::language::{LanguageCode, LanguagePair};
use iris_domain::ports::{EngineError, RequestKind, TranslateRequest, TranslationEngine};
use iris_engines::openai::{OpenAiCompatibleEngine, OpenAiEngineConfig};
use iris_engines::prompt::PromptProfile;
use serde_json::{Value, json};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const MODEL: &str = "hy-mt2-1.8b";
const API_KEY: &str = "session-key";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);
const SHORT_TIMEOUT: Duration = Duration::from_millis(200);
const SLOW_RESPONSE: Duration = Duration::from_secs(2);

fn config(base_url: &str, profile: PromptProfile) -> OpenAiEngineConfig {
    OpenAiEngineConfig {
        id: EngineId::new("external:lmstudio:hy-mt2-1.8b").unwrap(),
        base_url: base_url.to_owned(),
        model: MODEL.to_owned(),
        api_key: Some(API_KEY.to_owned()),
        kind: EngineKind::External,
        tier: Some(Tier::Medium),
        profile,
        request_timeout: REQUEST_TIMEOUT,
        allow_lan: false,
    }
}

fn request() -> TranslateRequest {
    TranslateRequest {
        text: "Hello world.".to_owned(),
        pair: LanguagePair::new(
            LanguageCode::parse("en").unwrap(),
            LanguageCode::parse("es").unwrap(),
        ),
        context: None,
        glossary: Vec::new(),
        kind: RequestKind::Paragraph,
        instruction: None,
    }
}

fn completion(content: &str) -> Value {
    json!({
        "id": "chatcmpl-1",
        "object": "chat.completion",
        "choices": [{"index": 0, "message": {"role": "assistant", "content": content}, "finish_reason": "stop"}]
    })
}

async fn engine_answering(
    response: ResponseTemplate,
    profile: PromptProfile,
) -> (MockServer, OpenAiCompatibleEngine) {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/chat/completions"))
        .respond_with(response)
        .mount(&server)
        .await;
    let engine = OpenAiCompatibleEngine::new(config(&server.uri(), profile)).unwrap();
    (server, engine)
}

fn unused_loopback_url() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    format!("http://127.0.0.1:{port}")
}

#[tokio::test]
async fn translates_and_sends_model_messages_sampling_and_auth() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/chat/completions"))
        .and(header("authorization", "Bearer session-key"))
        .respond_with(ResponseTemplate::new(200).set_body_json(completion("Hola mundo.")))
        .expect(1)
        .mount(&server)
        .await;
    let engine = OpenAiCompatibleEngine::new(config(&server.uri(), PromptProfile::HyMt)).unwrap();

    let translated = engine.translate(&request()).await.unwrap();

    assert_eq!(translated, "Hola mundo.");
    let received = server.received_requests().await.unwrap();
    let body: Value = serde_json::from_slice(&received[0].body).unwrap();
    assert_eq!(body["model"], MODEL);
    assert_eq!(body["stream"], false);
    assert_eq!(body["messages"].as_array().unwrap().len(), 1);
    assert_eq!(body["messages"][0]["role"], "user");
    assert_eq!(
        body["messages"][0]["content"],
        "Translate the following text into Spanish. Note that you should only output the translated result without any additional explanation:\n\nHello world."
    );
    assert_eq!(body["temperature"].as_f64().unwrap() as f32, 0.7);
    assert_eq!(body["top_p"].as_f64().unwrap() as f32, 0.6);
    assert_eq!(body["top_k"], 20);
    assert_eq!(body["repeat_penalty"].as_f64().unwrap() as f32, 1.05);
    assert!(body.get("chat_template_kwargs").is_none());
}

#[tokio::test]
async fn generic_profile_sends_its_sampling_and_disables_thinking() {
    let (server, engine) = engine_answering(
        ResponseTemplate::new(200).set_body_json(completion("Hola mundo.")),
        PromptProfile::Generic,
    )
    .await;

    engine.translate(&request()).await.unwrap();

    let received = server.received_requests().await.unwrap();
    let body: Value = serde_json::from_slice(&received[0].body).unwrap();
    assert_eq!(body["temperature"].as_f64().unwrap() as f32, 0.3);
    assert_eq!(body["top_p"].as_f64().unwrap() as f32, 0.8);
    assert_eq!(body["top_k"], 20);
    assert!(body.get("repeat_penalty").is_none());
    assert_eq!(
        body["chat_template_kwargs"],
        json!({"enable_thinking": false})
    );
}

#[tokio::test]
async fn descriptor_and_prompt_version_come_from_config() {
    let engine =
        OpenAiCompatibleEngine::new(config("http://127.0.0.1:1234", PromptProfile::Generic))
            .unwrap();

    assert_eq!(
        engine.descriptor().id.as_str(),
        "external:lmstudio:hy-mt2-1.8b"
    );
    assert_eq!(engine.descriptor().kind, EngineKind::External);
    assert_eq!(engine.descriptor().tier, Some(Tier::Medium));
    assert_eq!(engine.prompt_version(), PromptProfile::Generic.version());
}

#[tokio::test]
async fn strips_think_blocks_and_surrounding_whitespace() {
    let (_server, engine) = engine_answering(
        ResponseTemplate::new(200).set_body_json(completion(
            "<think>\nreasoning here\n</think>\n\n  Hola mundo.  \n",
        )),
        PromptProfile::Generic,
    )
    .await;

    assert_eq!(engine.translate(&request()).await.unwrap(), "Hola mundo.");
}

#[tokio::test]
async fn strips_reasoning_before_a_stray_closing_think_tag() {
    let (_server, engine) = engine_answering(
        ResponseTemplate::new(200).set_body_json(completion("reasoning\n</think>\nHola mundo.")),
        PromptProfile::Generic,
    )
    .await;

    assert_eq!(engine.translate(&request()).await.unwrap(), "Hola mundo.");
}

#[tokio::test]
async fn server_error_maps_to_rejected_with_status() {
    let (_server, engine) = engine_answering(ResponseTemplate::new(500), PromptProfile::HyMt).await;

    assert_eq!(
        engine.translate(&request()).await,
        Err(EngineError::Rejected { status: 500 })
    );
}

#[tokio::test]
async fn missing_content_maps_to_invalid_response() {
    let (_server, engine) = engine_answering(
        ResponseTemplate::new(200).set_body_json(json!({"choices": []})),
        PromptProfile::HyMt,
    )
    .await;

    assert_eq!(
        engine.translate(&request()).await,
        Err(EngineError::InvalidResponse)
    );
}

#[tokio::test]
async fn slow_server_maps_to_timeout() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/chat/completions"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(completion("Hola."))
                .set_delay(SLOW_RESPONSE),
        )
        .mount(&server)
        .await;
    let mut config = config(&server.uri(), PromptProfile::HyMt);
    config.request_timeout = SHORT_TIMEOUT;
    let engine = OpenAiCompatibleEngine::new(config).unwrap();

    assert_eq!(
        engine.translate(&request()).await,
        Err(EngineError::Timeout)
    );
}

#[tokio::test]
async fn unreachable_server_maps_to_unavailable() {
    let engine =
        OpenAiCompatibleEngine::new(config(&unused_loopback_url(), PromptProfile::HyMt)).unwrap();

    assert_eq!(
        engine.translate(&request()).await,
        Err(EngineError::Unavailable)
    );
}

#[tokio::test]
async fn is_available_when_models_endpoint_answers() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"object": "list", "data": [{"id": MODEL}]})),
        )
        .mount(&server)
        .await;
    let engine = OpenAiCompatibleEngine::new(config(&server.uri(), PromptProfile::HyMt)).unwrap();

    assert!(engine.is_available().await);
}

#[tokio::test]
async fn is_not_available_when_models_endpoint_fails_or_server_is_down() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&server)
        .await;
    let failing = OpenAiCompatibleEngine::new(config(&server.uri(), PromptProfile::HyMt)).unwrap();
    let down =
        OpenAiCompatibleEngine::new(config(&unused_loopback_url(), PromptProfile::HyMt)).unwrap();

    assert!(!failing.is_available().await);
    assert!(!down.is_available().await);
}

#[test]
fn refuses_public_host() {
    let result =
        OpenAiCompatibleEngine::new(config("http://api.example.com", PromptProfile::Generic));

    assert_eq!(result.err(), Some(EngineError::EndpointNotAllowed));
}

#[test]
fn refuses_lan_host_unless_allowed() {
    let refused =
        OpenAiCompatibleEngine::new(config("http://192.168.1.20:1234", PromptProfile::Generic));
    let mut allowed_config = config("http://192.168.1.20:1234", PromptProfile::Generic);
    allowed_config.allow_lan = true;

    assert_eq!(refused.err(), Some(EngineError::EndpointNotAllowed));
    assert!(OpenAiCompatibleEngine::new(allowed_config).is_ok());
}

#[test]
fn refuses_unparseable_base_url() {
    let result = OpenAiCompatibleEngine::new(config("not a url", PromptProfile::Generic));

    assert_eq!(result.err(), Some(EngineError::EndpointNotAllowed));
}

#[tokio::test]
async fn overrides_change_the_sent_temperature_prompt_and_version() {
    use iris_engines::prompt::PromptOverrides;
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/chat/completions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(completion("Hola mundo.")))
        .mount(&server)
        .await;
    let overrides = PromptOverrides {
        instructions: Some("Casual. {glossary} {context}".to_owned()),
        temperature: Some(0.2),
        reader_request: None,
    };
    let engine = OpenAiCompatibleEngine::new(config(&server.uri(), PromptProfile::Generic))
        .unwrap()
        .with_overrides(overrides.clone());

    engine.translate(&request()).await.unwrap();

    let received = server.received_requests().await.unwrap();
    let body: Value = serde_json::from_slice(&received[0].body).unwrap();
    assert_eq!(body["temperature"].as_f64().unwrap() as f32, 0.2);
    let content = body["messages"][0]["content"].as_str().unwrap();
    assert!(content.starts_with("Casual. none none\n"), "{content}");
    assert_eq!(
        engine.prompt_version(),
        PromptProfile::Generic.version_with(&overrides)
    );
    assert_ne!(engine.prompt_version(), PromptProfile::Generic.version());
}
