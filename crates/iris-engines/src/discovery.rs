use std::time::Duration;

use crate::http::{checked_base_url, fetch_models, local_client};

pub const LOOPBACK_HOST: &str = "127.0.0.1";
pub const LM_STUDIO_PORT: u16 = 1234;
pub const OLLAMA_PORT: u16 = 11434;
pub const DISCOVERY_TIMEOUT: Duration = Duration::from_millis(800);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LocalProvider {
    LmStudio,
    Ollama,
}

impl LocalProvider {
    pub const ALL: [Self; 2] = [Self::LmStudio, Self::Ollama];

    pub fn default_port(self) -> u16 {
        match self {
            Self::LmStudio => LM_STUDIO_PORT,
            Self::Ollama => OLLAMA_PORT,
        }
    }

    pub fn default_base_url(self) -> String {
        format!("http://{LOOPBACK_HOST}:{}", self.default_port())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeTarget {
    pub provider: LocalProvider,
    pub base_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredServer {
    pub provider: LocalProvider,
    pub base_url: String,
    pub models: Vec<String>,
}

pub fn default_probe_targets() -> Vec<ProbeTarget> {
    LocalProvider::ALL
        .into_iter()
        .map(|provider| ProbeTarget {
            provider,
            base_url: provider.default_base_url(),
        })
        .collect()
}

pub async fn discover_local_engines() -> Vec<DiscoveredServer> {
    discover_engines(&default_probe_targets(), DISCOVERY_TIMEOUT).await
}

pub async fn discover_engines(targets: &[ProbeTarget], timeout: Duration) -> Vec<DiscoveredServer> {
    let Ok(client) = local_client(timeout) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for target in targets {
        let Ok(base_url) = checked_base_url(&target.base_url, false) else {
            continue;
        };
        if let Ok(models) = fetch_models(&client, &base_url).await {
            found.push(DiscoveredServer {
                provider: target.provider,
                base_url,
                models,
            });
        }
    }
    found
}
