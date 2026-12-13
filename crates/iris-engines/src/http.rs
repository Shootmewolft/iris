use std::time::Duration;

use iris_domain::ports::EngineError;
use iris_domain::privacy::check_endpoint_host;
use reqwest::{Client, RequestBuilder, Url, redirect};
use serde::Deserialize;

pub(crate) const MODELS_PATH: &str = "/v1/models";
pub(crate) const CHAT_COMPLETIONS_PATH: &str = "/v1/chat/completions";
const PATH_SEPARATOR: char = '/';

#[derive(Debug, Deserialize)]
struct ModelList {
    data: Vec<ModelEntry>,
}

#[derive(Debug, Deserialize)]
struct ModelEntry {
    id: String,
}

pub(crate) fn checked_base_url(raw: &str, allow_lan: bool) -> Result<String, EngineError> {
    let url = Url::parse(raw.trim()).map_err(|_| EngineError::EndpointNotAllowed)?;
    let host = url.host_str().ok_or(EngineError::EndpointNotAllowed)?;
    check_endpoint_host(host, allow_lan).map_err(|_| EngineError::EndpointNotAllowed)?;
    Ok(raw.trim().trim_end_matches(PATH_SEPARATOR).to_owned())
}

pub(crate) fn local_client(timeout: Duration) -> Result<Client, EngineError> {
    Client::builder()
        .no_proxy()
        .redirect(redirect::Policy::none())
        .timeout(timeout)
        .build()
        .map_err(|_| EngineError::Unavailable)
}

pub(crate) fn transport_error(error: &reqwest::Error) -> EngineError {
    if error.is_timeout() {
        EngineError::Timeout
    } else {
        EngineError::Unavailable
    }
}

pub(crate) fn with_api_key(request: RequestBuilder, api_key: Option<&str>) -> RequestBuilder {
    match api_key {
        Some(key) => request.bearer_auth(key),
        None => request,
    }
}

pub(crate) async fn fetch_models(
    client: &Client,
    base_url: &str,
) -> Result<Vec<String>, EngineError> {
    let response = client
        .get(format!("{base_url}{MODELS_PATH}"))
        .send()
        .await
        .map_err(|error| transport_error(&error))?;
    let status = response.status();
    if !status.is_success() {
        return Err(EngineError::Rejected {
            status: status.as_u16(),
        });
    }
    let list: ModelList = response
        .json()
        .await
        .map_err(|_| EngineError::InvalidResponse)?;
    Ok(list.data.into_iter().map(|model| model.id).collect())
}
