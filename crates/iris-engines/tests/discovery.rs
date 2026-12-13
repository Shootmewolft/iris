#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::net::TcpListener;
use std::time::Duration;

use iris_engines::discovery::{
    DiscoveredServer, LocalProvider, ProbeTarget, default_probe_targets, discover_engines,
};
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const PROBE_TIMEOUT: Duration = Duration::from_millis(500);

fn unused_loopback_url() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    format!("http://127.0.0.1:{port}")
}

#[test]
fn default_targets_are_lm_studio_and_ollama_on_loopback() {
    let targets = default_probe_targets();

    assert_eq!(
        targets,
        vec![
            ProbeTarget {
                provider: LocalProvider::LmStudio,
                base_url: "http://127.0.0.1:1234".to_owned(),
            },
            ProbeTarget {
                provider: LocalProvider::Ollama,
                base_url: "http://127.0.0.1:11434".to_owned(),
            },
        ]
    );
}

#[tokio::test]
async fn finds_a_running_server_with_its_models_and_skips_absent_ones() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "list",
            "data": [{"id": "hy-mt2-1.8b"}, {"id": "qwen3.5-4b"}]
        })))
        .mount(&server)
        .await;
    let targets = vec![
        ProbeTarget {
            provider: LocalProvider::LmStudio,
            base_url: server.uri(),
        },
        ProbeTarget {
            provider: LocalProvider::Ollama,
            base_url: unused_loopback_url(),
        },
    ];

    let found = discover_engines(&targets, PROBE_TIMEOUT).await;

    assert_eq!(
        found,
        vec![DiscoveredServer {
            provider: LocalProvider::LmStudio,
            base_url: server.uri(),
            models: vec!["hy-mt2-1.8b".to_owned(), "qwen3.5-4b".to_owned()],
        }]
    );
}

#[tokio::test]
async fn never_probes_non_loopback_targets() {
    let targets = vec![ProbeTarget {
        provider: LocalProvider::Ollama,
        base_url: "http://192.168.1.20:11434".to_owned(),
    }];

    assert!(discover_engines(&targets, PROBE_TIMEOUT).await.is_empty());
}
