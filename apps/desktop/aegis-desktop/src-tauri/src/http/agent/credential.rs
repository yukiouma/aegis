//! HTTP functions under `/api/agent/credentials`.
//!
//! A credential is one LLM service's name, endpoint, API key and model,
//! shared by the whole application. The server discloses the API key on
//! the single-credential reads and on every write response; the list
//! carries `apiKey: null`. Masking is the frontend's job, not this
//! layer's.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::http::client::HttpClient;
use crate::http::dto::ApiError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialViewResponse {
    pub id: Uuid,
    pub name: String,
    pub base_url: String,
    /// `None` on the list response: the server does not disclose the key there.
    pub api_key: Option<String>,
    pub model_id: String,
    pub context_window: Option<i32>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialListResponse {
    pub credentials: Vec<CredentialViewResponse>,
}

pub async fn list(c: &HttpClient) -> Result<Vec<CredentialViewResponse>, ApiError> {
    let resp: CredentialListResponse = c
        .request(reqwest::Method::GET, "/api/agent/credentials", None::<&()>)
        .await?;
    Ok(resp.credentials)
}

pub async fn get_by_id(c: &HttpClient, id: Uuid) -> Result<CredentialViewResponse, ApiError> {
    c.request(
        reqwest::Method::GET,
        &format!("/api/agent/credentials/{id}"),
        None::<&()>,
    )
    .await
}

/// The credential the application calls a model with.
///
/// Unlike [`list`], the server discloses the api key here: the
/// desktop needs it to call the model. **It is a Rust-side call
/// only** — no Tauri command may return the api key to the webview.
pub async fn get_active(c: &HttpClient) -> Result<CredentialViewResponse, ApiError> {
    c.request(
        reqwest::Method::GET,
        "/api/agent/credentials/active",
        None::<&()>,
    )
    .await
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCredentialRequest {
    pub name: String,
    pub base_url: String,
    pub api_key: String,
    pub model_id: String,
    pub context_window: Option<i32>,
}

pub async fn create(
    c: &HttpClient,
    body: CreateCredentialRequest,
) -> Result<CredentialViewResponse, ApiError> {
    c.request(reqwest::Method::POST, "/api/agent/credentials", Some(&body))
        .await
}

/// The fields an update may change. Every field is optional: one that is
/// absent leaves the stored value alone.
///
/// `context_window` has a third state. The outer `None` omits the field,
/// which leaves the window alone; `Some(None)` sends `null`, which clears
/// it; `Some(Some(n))` replaces it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCredentialRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_window: Option<Option<i32>>,
}

pub async fn update(
    c: &HttpClient,
    id: Uuid,
    body: UpdateCredentialRequest,
) -> Result<CredentialViewResponse, ApiError> {
    c.request(
        reqwest::Method::PATCH,
        &format!("/api/agent/credentials/{id}"),
        Some(&body),
    )
    .await
}

pub async fn delete(c: &HttpClient, id: Uuid) -> Result<(), ApiError> {
    // Use `request_bytes` so we don't try to deserialize an empty 204 body
    // into a typed TResp.
    let _ = c
        .request_bytes(
            reqwest::Method::DELETE,
            &format!("/api/agent/credentials/{id}"),
            None::<&()>,
        )
        .await?;
    Ok(())
}

pub async fn activate(c: &HttpClient, id: Uuid) -> Result<CredentialViewResponse, ApiError> {
    c.request(
        reqwest::Method::POST,
        &format!("/api/agent/credentials/{id}/activate"),
        None::<&()>,
    )
    .await
}

pub async fn deactivate(c: &HttpClient, id: Uuid) -> Result<CredentialViewResponse, ApiError> {
    c.request(
        reqwest::Method::POST,
        &format!("/api/agent/credentials/{id}/deactivate"),
        None::<&()>,
    )
    .await
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};
    use std::sync::Arc;
    use uuid::Uuid;
    use wiremock::matchers::{body_json, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::http::client::{HttpClient, MemoryStore, TokenStore};

    /// A credential id the server would hand out.
    const ID: &str = "6f0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11";

    async fn client(server: &MockServer) -> HttpClient {
        let store = Arc::new(MemoryStore::default());
        let _ = store.set_access_token("AT").await;
        let _ = store.set_refresh_token("RT").await;
        HttpClient::new(server.uri(), store)
    }

    #[tokio::test]
    async fn list_returns_the_credentials_the_server_sent() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/agent/credentials"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "credentials": [{
                    "id": ID,
                    "name": "local",
                    "baseUrl": "http://localhost:11434",
                    "apiKey": null,
                    "modelId": "gpt-oss:20b",
                    "contextWindow": 4096,
                    "isActive": true,
                    "createdAt": "2026-01-01T00:00:00Z",
                    "updatedAt": "2026-01-02T00:00:00Z"
                }]
            })))
            .mount(&server)
            .await;

        let credentials = list(&client(&server).await).await.unwrap();

        assert_eq!(credentials.len(), 1);
        let credential = &credentials[0];
        assert_eq!(credential.id, Uuid::parse_str(ID).unwrap());
        assert_eq!(credential.name, "local");
        assert_eq!(credential.base_url, "http://localhost:11434");
        assert_eq!(credential.api_key, None);
        assert_eq!(credential.model_id, "gpt-oss:20b");
        assert_eq!(credential.context_window, Some(4096));
        assert!(credential.is_active);
        assert_eq!(
            credential.created_at,
            Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
        );
        assert_eq!(
            credential.updated_at,
            Utc.with_ymd_and_hms(2026, 1, 2, 0, 0, 0).unwrap()
        );
    }

    #[tokio::test]
    async fn get_by_id_returns_the_credential_with_its_key() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(format!("/api/agent/credentials/{ID}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id": ID,
                "name": "local",
                "baseUrl": "http://localhost:11434",
                "apiKey": "sk-secret",
                "modelId": "gpt-oss:20b",
                "contextWindow": null,
                "isActive": false,
                "createdAt": "2026-01-01T00:00:00Z",
                "updatedAt": "2026-01-02T00:00:00Z"
            })))
            .mount(&server)
            .await;

        let credential = get_by_id(&client(&server).await, Uuid::parse_str(ID).unwrap())
            .await
            .unwrap();

        assert_eq!(credential.api_key.as_deref(), Some("sk-secret"));
        assert_eq!(credential.context_window, None);
        assert!(!credential.is_active);
    }

    #[tokio::test]
    async fn get_active_returns_the_credential_in_use_with_its_key() {
        // The active credential is the one the desktop calls the model
        // with, so it carries the api key and the context window.
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/agent/credentials/active"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id": ID,
                "name": "local",
                "baseUrl": "http://localhost:11434",
                "apiKey": "sk-secret",
                "modelId": "gpt-oss:20b",
                "contextWindow": 4096,
                "isActive": true,
                "createdAt": "2026-01-01T00:00:00Z",
                "updatedAt": "2026-01-02T00:00:00Z"
            })))
            .mount(&server)
            .await;

        let credential = get_active(&client(&server).await).await.unwrap();

        assert_eq!(credential.id, Uuid::parse_str(ID).unwrap());
        assert_eq!(credential.api_key.as_deref(), Some("sk-secret"));
        assert_eq!(credential.context_window, Some(4096));
        assert!(credential.is_active);
    }

    #[tokio::test]
    async fn create_posts_the_credential_and_returns_it() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/agent/credentials"))
            .and(body_json(serde_json::json!({
                "name": "local",
                "baseUrl": "http://localhost:11434",
                "apiKey": "sk-secret",
                "modelId": "gpt-oss:20b",
                "contextWindow": 4096
            })))
            .respond_with(ResponseTemplate::new(201).set_body_json(serde_json::json!({
                "id": ID,
                "name": "local",
                "baseUrl": "http://localhost:11434",
                "apiKey": "sk-secret",
                "modelId": "gpt-oss:20b",
                "contextWindow": 4096,
                "isActive": false,
                "createdAt": "2026-01-01T00:00:00Z",
                "updatedAt": "2026-01-01T00:00:00Z"
            })))
            .mount(&server)
            .await;

        let credential = create(
            &client(&server).await,
            CreateCredentialRequest {
                name: "local".into(),
                base_url: "http://localhost:11434".into(),
                api_key: "sk-secret".into(),
                model_id: "gpt-oss:20b".into(),
                context_window: Some(4096),
            },
        )
        .await
        .unwrap();

        assert_eq!(credential.id, Uuid::parse_str(ID).unwrap());
        assert!(!credential.is_active);
    }

    #[tokio::test]
    async fn update_patches_only_the_fields_it_was_given() {
        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path(format!("/api/agent/credentials/{ID}")))
            .and(body_json(serde_json::json!({
                "name": "renamed",
                "modelId": "gpt-oss:20b",
                "contextWindow": null
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id": ID,
                "name": "renamed",
                "baseUrl": "http://localhost:11434",
                "apiKey": "sk-secret",
                "modelId": "gpt-oss:20b",
                "contextWindow": null,
                "isActive": true,
                "createdAt": "2026-01-01T00:00:00Z",
                "updatedAt": "2026-03-01T00:00:00Z"
            })))
            .mount(&server)
            .await;

        let credential = update(
            &client(&server).await,
            Uuid::parse_str(ID).unwrap(),
            UpdateCredentialRequest {
                name: Some("renamed".into()),
                base_url: None,
                api_key: None,
                model_id: Some("gpt-oss:20b".into()),
                context_window: Some(None),
            },
        )
        .await
        .unwrap();

        assert_eq!(credential.name, "renamed");
        assert_eq!(credential.context_window, None);
    }

    #[test]
    fn update_distinguishes_absent_null_and_value_for_the_context_window() {
        let absent = UpdateCredentialRequest {
            name: None,
            base_url: None,
            api_key: None,
            model_id: None,
            context_window: None,
        };
        let cleared = UpdateCredentialRequest {
            context_window: Some(None),
            ..absent.clone()
        };
        let replaced = UpdateCredentialRequest {
            context_window: Some(Some(4096)),
            ..absent.clone()
        };

        assert_eq!(serde_json::to_string(&absent).unwrap(), "{}");
        assert_eq!(
            serde_json::to_string(&cleared).unwrap(),
            r#"{"contextWindow":null}"#
        );
        assert_eq!(
            serde_json::to_string(&replaced).unwrap(),
            r#"{"contextWindow":4096}"#
        );
    }

    #[tokio::test]
    async fn delete_succeeds_on_an_empty_response() {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path(format!("/api/agent/credentials/{ID}")))
            .respond_with(ResponseTemplate::new(204))
            .mount(&server)
            .await;

        delete(&client(&server).await, Uuid::parse_str(ID).unwrap())
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn activate_posts_to_the_credential_and_returns_it_active() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(format!("/api/agent/credentials/{ID}/activate")))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id": ID,
                "name": "local",
                "baseUrl": "http://localhost:11434",
                "apiKey": "sk-secret",
                "modelId": "gpt-oss:20b",
                "contextWindow": 4096,
                "isActive": true,
                "createdAt": "2026-01-01T00:00:00Z",
                "updatedAt": "2026-01-02T00:00:00Z"
            })))
            .mount(&server)
            .await;

        let credential = activate(&client(&server).await, Uuid::parse_str(ID).unwrap())
            .await
            .unwrap();

        assert!(credential.is_active);
    }

    #[tokio::test]
    async fn deactivate_posts_to_the_credential_and_returns_it_inactive() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(format!("/api/agent/credentials/{ID}/deactivate")))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id": ID,
                "name": "local",
                "baseUrl": "http://localhost:11434",
                "apiKey": "sk-secret",
                "modelId": "gpt-oss:20b",
                "contextWindow": 4096,
                "isActive": false,
                "createdAt": "2026-01-01T00:00:00Z",
                "updatedAt": "2026-01-02T00:00:00Z"
            })))
            .mount(&server)
            .await;

        let credential = deactivate(&client(&server).await, Uuid::parse_str(ID).unwrap())
            .await
            .unwrap();

        assert!(!credential.is_active);
    }
}
