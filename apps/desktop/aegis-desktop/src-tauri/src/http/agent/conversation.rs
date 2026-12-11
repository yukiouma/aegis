//! HTTP functions under `/api/agent/conversations`.
//!
//! A conversation is the tree of turns the server owns: the user's
//! turns, the agent's replies, and the summaries that stand in for a
//! prefix of a branch. The desktop reads the tree, appends the user's
//! turn and the agent's reply, and records a summary when the branch
//! outgrows the model's context window.
//!
//! The wire DTOs mirror the server's
//! `apps/server/aegis-server/src/transport/http/dto.rs` (the
//! `// -- agent ---` section) field for field.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::http::client::HttpClient;
use crate::http::dto::ApiError;

/// Wire-level mirror of the server's `dto::TurnRole`.
///
/// A conversation tree alternates strictly `user → agent → user →
/// agent`, and every conversation is rooted in a single `system` turn
/// that holds the system prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnRole {
    User,
    Agent,
    System,
}

/// Wire-level mirror of the server's `dto::PartKind`.
///
/// A turn is read as a whole set of parts. The prose kinds carry
/// `text`; the structured ones carry `data`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PartKind {
    Text,
    Reasoning,
    ToolCall,
    ToolResult,
    Error,
}

/// One ordered component of a turn. Mirrors the server's
/// `dto::PartViewResponse`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartViewResponse {
    pub id: Uuid,
    pub ordinal: i32,
    pub kind: PartKind,
    pub text: Option<String>,
    pub data: Option<serde_json::Value>,
}

/// One node of the conversation tree. Mirrors the server's
/// `dto::TurnViewResponse`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TurnViewResponse {
    pub id: Uuid,
    pub parent_turn_id: Option<Uuid>,
    pub role: TurnRole,
    pub created_at: DateTime<Utc>,
    pub parts: Vec<PartViewResponse>,
}

/// The agent's account of the turns below a point on a branch.
/// Mirrors the server's `dto::SummaryViewResponse`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SummaryViewResponse {
    pub id: Uuid,
    pub upto_turn_id: Uuid,
    pub text: String,
    pub created_at: DateTime<Utc>,
}

/// A conversation and its whole tree. Mirrors the server's
/// `dto::ConversationViewResponse`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationViewResponse {
    pub id: Uuid,
    pub owner_code: String,
    pub title: String,
    pub current_leaf_turn_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// Every turn in the conversation, not only the active branch.
    pub turns: Vec<TurnViewResponse>,
    /// The turns of the active branch, ordered root to leaf.
    pub active_path: Vec<Uuid>,
    /// Only the summaries valid for the active branch.
    pub summaries: Vec<SummaryViewResponse>,
}

/// A conversation as the list shows it. Mirrors the server's
/// `dto::ConversationSummaryViewResponse`.
///
/// The **title** is the conversation's name — the first thing said in
/// it — and the preview is the most recent thing said on its active
/// branch. The list shows the title; the preview is not read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationSummaryViewResponse {
    pub id: Uuid,
    pub title: String,
    pub preview: Option<String>,
    pub current_leaf_turn_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// The caller's conversations. Mirrors the server's
/// `dto::ConversationListResponse`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationListResponse {
    pub conversations: Vec<ConversationSummaryViewResponse>,
}

/// Create a conversation. Mirrors the server's
/// `dto::CreateConversationRequest`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateConversationRequest {
    pub system_prompt: Option<String>,
}

/// Create a conversation.
pub async fn create(
    c: &HttpClient,
    body: CreateConversationRequest,
) -> Result<ConversationViewResponse, ApiError> {
    c.request(
        reqwest::Method::POST,
        "/api/agent/conversations",
        Some(&body),
    )
    .await
}

/// Read a conversation: its turns and their parts, the active
/// branch's turn ids, and the summaries valid for that branch.
pub async fn get_by_id(c: &HttpClient, id: Uuid) -> Result<ConversationViewResponse, ApiError> {
    c.request(
        reqwest::Method::GET,
        &format!("/api/agent/conversations/{id}"),
        None::<&()>,
    )
    .await
}

/// List the caller's conversations, most recently used first.
///
/// The server answers with the list envelope; the envelope is unwrapped
/// here, so the caller gets the conversations themselves.
pub async fn list(c: &HttpClient) -> Result<Vec<ConversationSummaryViewResponse>, ApiError> {
    let response: ConversationListResponse = c
        .request(
            reqwest::Method::GET,
            "/api/agent/conversations",
            None::<&()>,
        )
        .await?;
    Ok(response.conversations)
}

/// Remove a conversation, with its turns, its parts and its summaries.
pub async fn delete(c: &HttpClient, id: Uuid) -> Result<(), ApiError> {
    // Use `request_bytes` so we don't try to deserialize an empty 204
    // body into a typed TResp.
    let _ = c
        .request_bytes(
            reqwest::Method::DELETE,
            &format!("/api/agent/conversations/{id}"),
            None::<&()>,
        )
        .await?;
    Ok(())
}

/// Send a user message. Mirrors the server's `dto::SendMessageRequest`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendMessageRequest {
    /// The caller's own id for the turn it renders. Supplying it
    /// makes the write idempotent.
    pub turn_id: Option<Uuid>,
    pub text: String,
}

/// One part of a reply. Mirrors the server's `dto::PartDataRequest`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartDataRequest {
    pub kind: PartKind,
    pub text: Option<String>,
    pub data: Option<serde_json::Value>,
}

/// Record the agent's reply. Mirrors the server's
/// `dto::RecordReplyRequest`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordReplyRequest {
    pub turn_id: Option<Uuid>,
    /// The user turn this reply answers.
    pub parent_turn_id: Uuid,
    pub parts: Vec<PartDataRequest>,
}

/// Store a summary against the turn it covers through. Mirrors the
/// server's `dto::CreateSummaryRequest`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSummaryRequest {
    pub upto_turn_id: Uuid,
    pub text: String,
}

/// Append the user's turn to a conversation.
pub async fn send_message(
    c: &HttpClient,
    id: Uuid,
    body: SendMessageRequest,
) -> Result<TurnViewResponse, ApiError> {
    c.request(
        reqwest::Method::POST,
        &format!("/api/agent/conversations/{id}/messages"),
        Some(&body),
    )
    .await
}

/// Append the agent's turn to a conversation.
pub async fn record_reply(
    c: &HttpClient,
    id: Uuid,
    body: RecordReplyRequest,
) -> Result<TurnViewResponse, ApiError> {
    c.request(
        reqwest::Method::POST,
        &format!("/api/agent/conversations/{id}/replies"),
        Some(&body),
    )
    .await
}

/// Record a summary against the turn it covers through.
pub async fn create_summary(
    c: &HttpClient,
    id: Uuid,
    body: CreateSummaryRequest,
) -> Result<SummaryViewResponse, ApiError> {
    c.request(
        reqwest::Method::POST,
        &format!("/api/agent/conversations/{id}/summaries"),
        Some(&body),
    )
    .await
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use uuid::Uuid;
    use wiremock::matchers::{body_json, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::http::client::{HttpClient, MemoryStore, TokenStore};

    /// The ids the server would hand out.
    const CONVERSATION_ID: &str = "6f0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11";
    const SYSTEM_TURN_ID: &str = "11111111-1111-4111-8111-111111111111";
    const USER_TURN_ID: &str = "22222222-2222-4222-8222-222222222222";
    const AGENT_TURN_ID: &str = "33333333-3333-4333-8333-333333333333";
    const PART_ID: &str = "44444444-4444-4444-8444-444444444444";
    const SUMMARY_ID: &str = "55555555-5555-4555-8555-555555555555";

    async fn client(server: &MockServer) -> HttpClient {
        let store = Arc::new(MemoryStore::default());
        let _ = store.set_access_token("AT").await;
        let _ = store.set_refresh_token("RT").await;
        HttpClient::new(server.uri(), store)
    }

    /// A conversation as the server sends it: the system turn that
    /// roots the tree, the user's turn below it, and a summary that
    /// covers the user's turn.
    fn conversation_body() -> serde_json::Value {
        serde_json::json!({
            "id": CONVERSATION_ID,
            "ownerCode": "u1",
            "title": "New conversation",
            "currentLeafTurnId": USER_TURN_ID,
            "createdAt": "2026-01-01T00:00:00Z",
            "updatedAt": "2026-01-02T00:00:00Z",
            "turns": [
                {
                    "id": SYSTEM_TURN_ID,
                    "parentTurnId": null,
                    "role": "system",
                    "createdAt": "2026-01-01T00:00:00Z",
                    "parts": [
                        {
                            "id": PART_ID,
                            "ordinal": 0,
                            "kind": "text",
                            "text": "Be brief.",
                            "data": null
                        }
                    ]
                },
                {
                    "id": USER_TURN_ID,
                    "parentTurnId": SYSTEM_TURN_ID,
                    "role": "user",
                    "createdAt": "2026-01-01T00:01:00Z",
                    "parts": [
                        {
                            "id": PART_ID,
                            "ordinal": 0,
                            "kind": "text",
                            "text": "hello",
                            "data": null
                        }
                    ]
                }
            ],
            "activePath": [SYSTEM_TURN_ID, USER_TURN_ID],
            "summaries": [
                {
                    "id": SUMMARY_ID,
                    "uptoTurnId": USER_TURN_ID,
                    "text": "the gist",
                    "createdAt": "2026-01-01T00:02:00Z"
                }
            ]
        })
    }

    #[tokio::test]
    async fn create_posts_the_system_prompt_and_returns_the_conversation() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/agent/conversations"))
            .and(body_json(serde_json::json!({"systemPrompt": "Be brief."})))
            .respond_with(ResponseTemplate::new(201).set_body_json(conversation_body()))
            .mount(&server)
            .await;

        let conversation = create(
            &client(&server).await,
            CreateConversationRequest {
                system_prompt: Some("Be brief.".into()),
            },
        )
        .await
        .unwrap();

        assert_eq!(conversation.id, Uuid::parse_str(CONVERSATION_ID).unwrap());
        assert_eq!(conversation.owner_code, "u1");
        assert_eq!(conversation.title, "New conversation");
        assert_eq!(conversation.turns.len(), 2);
        assert_eq!(conversation.active_path.len(), 2);
        assert_eq!(conversation.summaries.len(), 1);
    }

    #[tokio::test]
    async fn get_by_id_returns_the_turns_the_branch_and_the_summaries() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(format!("/api/agent/conversations/{CONVERSATION_ID}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(conversation_body()))
            .mount(&server)
            .await;

        let conversation = get_by_id(
            &client(&server).await,
            Uuid::parse_str(CONVERSATION_ID).unwrap(),
        )
        .await
        .unwrap();

        // The system turn roots the tree and carries the instructions.
        let system = &conversation.turns[0];
        assert_eq!(system.role, TurnRole::System);
        assert_eq!(system.parent_turn_id, None);
        assert_eq!(system.parts[0].kind, PartKind::Text);
        assert_eq!(system.parts[0].text.as_deref(), Some("Be brief."));
        assert_eq!(system.parts[0].data, None);

        // The user's turn hangs off it.
        let user = &conversation.turns[1];
        assert_eq!(user.role, TurnRole::User);
        assert_eq!(
            user.parent_turn_id,
            Some(Uuid::parse_str(SYSTEM_TURN_ID).unwrap())
        );
        assert_eq!(user.parts[0].text.as_deref(), Some("hello"));

        // The branch is root to leaf; the summary is keyed by the turn
        // it covers through.
        assert_eq!(
            conversation.active_path,
            vec![
                Uuid::parse_str(SYSTEM_TURN_ID).unwrap(),
                Uuid::parse_str(USER_TURN_ID).unwrap()
            ]
        );
        assert_eq!(conversation.summaries.len(), 1);
        assert_eq!(
            conversation.summaries[0].upto_turn_id,
            Uuid::parse_str(USER_TURN_ID).unwrap()
        );
        assert_eq!(conversation.summaries[0].text, "the gist");
    }

    /// The list the server sends back: one conversation, with the
    /// title that names it and the preview of its latest turn.
    fn conversation_list_body() -> serde_json::Value {
        serde_json::json!({
            "conversations": [
                {
                    "id": CONVERSATION_ID,
                    "title": "how do I model a trial?",
                    "preview": "the gist",
                    "currentLeafTurnId": USER_TURN_ID,
                    "createdAt": "2026-01-01T00:00:00Z",
                    "updatedAt": "2026-01-02T00:00:00Z"
                }
            ]
        })
    }

    #[tokio::test]
    async fn list_returns_the_callers_conversations_with_their_titles() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/agent/conversations"))
            .respond_with(ResponseTemplate::new(200).set_body_json(conversation_list_body()))
            .mount(&server)
            .await;

        let conversations = list(&client(&server).await).await.unwrap();

        assert_eq!(conversations.len(), 1);
        assert_eq!(
            conversations[0].id,
            Uuid::parse_str(CONVERSATION_ID).unwrap()
        );
        // The title is the conversation's name: the first thing said in
        // it. The list shows it.
        assert_eq!(conversations[0].title, "how do I model a trial?");
        assert_eq!(conversations[0].preview.as_deref(), Some("the gist"));
    }

    #[tokio::test]
    async fn delete_asks_the_server_to_remove_the_conversation() {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path(format!("/api/agent/conversations/{CONVERSATION_ID}")))
            .respond_with(ResponseTemplate::new(204))
            .mount(&server)
            .await;

        delete(
            &client(&server).await,
            Uuid::parse_str(CONVERSATION_ID).unwrap(),
        )
        .await
        .unwrap();

        server.verify().await;
    }

    /// The user's turn as the server sends it back.
    fn user_turn_body() -> serde_json::Value {
        serde_json::json!({
            "id": USER_TURN_ID,
            "parentTurnId": SYSTEM_TURN_ID,
            "role": "user",
            "createdAt": "2026-01-01T00:01:00Z",
            "parts": [
                {
                    "id": PART_ID,
                    "ordinal": 0,
                    "kind": "text",
                    "text": "hello",
                    "data": null
                }
            ]
        })
    }

    #[tokio::test]
    async fn send_message_posts_the_turn_id_the_caller_minted() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(format!(
                "/api/agent/conversations/{CONVERSATION_ID}/messages"
            )))
            .and(body_json(serde_json::json!({
                "turnId": USER_TURN_ID,
                "text": "hello"
            })))
            .respond_with(ResponseTemplate::new(201).set_body_json(user_turn_body()))
            .mount(&server)
            .await;

        let turn = send_message(
            &client(&server).await,
            Uuid::parse_str(CONVERSATION_ID).unwrap(),
            SendMessageRequest {
                turn_id: Some(Uuid::parse_str(USER_TURN_ID).unwrap()),
                text: "hello".into(),
            },
        )
        .await
        .unwrap();

        assert_eq!(turn.id, Uuid::parse_str(USER_TURN_ID).unwrap());
        assert_eq!(turn.role, TurnRole::User);
        assert_eq!(turn.parts[0].kind, PartKind::Text);
        assert_eq!(turn.parts[0].text.as_deref(), Some("hello"));
    }

    #[tokio::test]
    async fn record_reply_posts_one_part_per_event_and_returns_the_agents_turn() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(format!(
                "/api/agent/conversations/{CONVERSATION_ID}/replies"
            )))
            .and(body_json(serde_json::json!({
                "turnId": AGENT_TURN_ID,
                "parentTurnId": USER_TURN_ID,
                "parts": [
                    {"kind": "text", "text": "the answer", "data": null},
                    {
                        "kind": "tool_call",
                        "text": null,
                        "data": {"callId": "c1", "name": "list_projects"}
                    }
                ]
            })))
            .respond_with(ResponseTemplate::new(201).set_body_json(serde_json::json!({
                "id": AGENT_TURN_ID,
                "parentTurnId": USER_TURN_ID,
                "role": "agent",
                "createdAt": "2026-01-01T00:02:00Z",
                "parts": []
            })))
            .mount(&server)
            .await;

        let turn = record_reply(
            &client(&server).await,
            Uuid::parse_str(CONVERSATION_ID).unwrap(),
            RecordReplyRequest {
                turn_id: Some(Uuid::parse_str(AGENT_TURN_ID).unwrap()),
                parent_turn_id: Uuid::parse_str(USER_TURN_ID).unwrap(),
                parts: vec![
                    PartDataRequest {
                        kind: PartKind::Text,
                        text: Some("the answer".into()),
                        data: None,
                    },
                    PartDataRequest {
                        kind: PartKind::ToolCall,
                        text: None,
                        data: Some(serde_json::json!({
                            "callId": "c1",
                            "name": "list_projects"
                        })),
                    },
                ],
            },
        )
        .await
        .unwrap();

        assert_eq!(turn.id, Uuid::parse_str(AGENT_TURN_ID).unwrap());
        assert_eq!(turn.role, TurnRole::Agent);
        assert_eq!(
            turn.parent_turn_id,
            Some(Uuid::parse_str(USER_TURN_ID).unwrap())
        );
    }

    #[tokio::test]
    async fn create_summary_posts_the_turn_the_summary_covers_through() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(format!(
                "/api/agent/conversations/{CONVERSATION_ID}/summaries"
            )))
            .and(body_json(serde_json::json!({
                "uptoTurnId": USER_TURN_ID,
                "text": "the gist"
            })))
            .respond_with(ResponseTemplate::new(201).set_body_json(serde_json::json!({
                "id": SUMMARY_ID,
                "uptoTurnId": USER_TURN_ID,
                "text": "the gist",
                "createdAt": "2026-01-01T00:03:00Z"
            })))
            .mount(&server)
            .await;

        let summary = create_summary(
            &client(&server).await,
            Uuid::parse_str(CONVERSATION_ID).unwrap(),
            CreateSummaryRequest {
                upto_turn_id: Uuid::parse_str(USER_TURN_ID).unwrap(),
                text: "the gist".into(),
            },
        )
        .await
        .unwrap();

        assert_eq!(summary.id, Uuid::parse_str(SUMMARY_ID).unwrap());
        assert_eq!(summary.upto_turn_id, Uuid::parse_str(USER_TURN_ID).unwrap());
        assert_eq!(summary.text, "the gist");
    }

    #[test]
    fn the_part_kinds_serialize_snake_case() {
        assert_eq!(serde_json::to_string(&PartKind::Text).unwrap(), "\"text\"");
        assert_eq!(
            serde_json::to_string(&PartKind::Reasoning).unwrap(),
            "\"reasoning\""
        );
        assert_eq!(
            serde_json::to_string(&PartKind::ToolCall).unwrap(),
            "\"tool_call\""
        );
        assert_eq!(
            serde_json::to_string(&PartKind::ToolResult).unwrap(),
            "\"tool_result\""
        );
        assert_eq!(
            serde_json::to_string(&PartKind::Error).unwrap(),
            "\"error\""
        );
    }

    #[test]
    fn the_turn_roles_serialize_snake_case() {
        assert_eq!(serde_json::to_string(&TurnRole::User).unwrap(), "\"user\"");
        assert_eq!(
            serde_json::to_string(&TurnRole::Agent).unwrap(),
            "\"agent\""
        );
        assert_eq!(
            serde_json::to_string(&TurnRole::System).unwrap(),
            "\"system\""
        );
    }
}
