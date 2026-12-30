//! Mission + assignee CRUD. Wire DTOs mirror the server's
//! `apps/server/aegis-server/src/transport/http/dto.rs` lines 2460-2653 —
//! the "Mission wire DTOs" section, from the kind and role enums to the
//! batch body.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::client::HttpClient;
use super::dto::ApiError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MissionKind {
    Crf,
    SdtmSpec,
    SdtmProgramming,
    AdamSpec,
    AdamProgramming,
    Tfl,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MissionRole {
    Dev,
    Qc,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssigneeDataArg {
    pub user_code: String,
    pub role: MissionRole,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssigneeViewResponse {
    pub id: i64,
    pub user_code: String,
    pub role: MissionRole,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MissionViewResponse {
    pub id: i64,
    pub project_code: String,
    pub mission_kind: MissionKind,
    pub mission_code: String,
    /// Free text saying what the mission is for. Absent when there is
    /// nothing to say.
    ///
    /// The server always sends the key, `null` when the mission has no
    /// description. It defaults here so that a server which has not
    /// learned the description yet still parses.
    #[serde(default)]
    pub mission_description: Option<String>,
    pub assignees: Vec<AssigneeViewResponse>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MissionListResponse {
    pub missions: Vec<MissionViewResponse>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateMissionRequest {
    pub project_code: String,
    pub mission_kind: MissionKind,
    pub mission_code: String,
    /// Free text saying what the mission is for. Absent when the leader
    /// had nothing to say.
    #[serde(default)]
    pub mission_description: Option<String>,
    pub assignees: Vec<AssigneeDataArg>,
}

/// One mission in a batch create — the code that names it and the
/// description it carries.
///
/// The description is optional: a mission in a batch may have nothing to
/// say. A batch is machine-made in the desktop, so it sends no description
/// at all, but the wire carries the slot because the server's body has
/// one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchMissionRequest {
    pub mission_code: String,
    #[serde(default)]
    pub mission_description: Option<String>,
}

/// The body of a batch mission create.
///
/// Every mission in the batch shares one project and one kind, and
/// differs only in its mission code and its description. A batch-created
/// mission carries no assignee.
///
/// The body is a list of missions, not a list of codes. The codes-only
/// body the server used to take is refused with a 422, and the desktop
/// was still sending it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchCreateMissionsRequest {
    pub project_code: String,
    pub mission_kind: MissionKind,
    pub missions: Vec<BatchMissionRequest>,
}

// ===========================================================================
// Mission-issue wire DTOs — mirror `apps/server/aegis-server/src/transport/
// http/dto.rs` lines 2654-2793. State is snake_case so the TS client can
// `switch` directly; the rest is camelCase per CLAUDE.md §"Wire DTOs are
// duplicated by hand".
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IssueState {
    Opened,
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueCommentViewResponse {
    pub user: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueViewResponse {
    pub id: i64,
    pub mission_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_item: Option<String>,
    pub issuer: String,
    pub description: String,
    pub state: IssueState,
    pub comments: Vec<IssueCommentViewResponse>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueListResponse {
    pub issues: Vec<IssueViewResponse>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateIssueRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_item: Option<String>,
    pub description: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PatchIssueStateRequest {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateIssueDescriptionRequest {
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppendCommentRequest {
    pub content: String,
}

pub async fn list_by_project(
    c: &HttpClient,
    project_code: &str,
    kind: Option<MissionKind>,
) -> Result<Vec<MissionViewResponse>, ApiError> {
    // The server accepts `?kind=crf` etc.; we serialize the typed enum
    // via `serde_json` and pass it as a single query string value.
    let mut url = format!("/api/mission/by-project/{project_code}");
    if let Some(k) = kind {
        let kind_str = serde_json::to_string(&k)
            .map_err(|e| ApiError::Parse {
                message: e.to_string(),
            })?
            .trim_matches('"')
            .to_string();
        url.push_str("?kind=");
        url.push_str(&kind_str);
    }
    let resp: MissionListResponse = c.request(reqwest::Method::GET, &url, None::<&()>).await?;
    Ok(resp.missions)
}

pub async fn add_assignee(
    c: &HttpClient,
    mission_id: i64,
    body: AssigneeDataArg,
) -> Result<AssigneeViewResponse, ApiError> {
    c.request(
        reqwest::Method::POST,
        &format!("/api/mission/{mission_id}/assignee"),
        Some(&body),
    )
    .await
}

pub async fn remove_assignee(
    c: &HttpClient,
    mission_id: i64,
    assignee_id: i64,
) -> Result<(), ApiError> {
    // Use `request_bytes` + `let _ = ...` so an empty 204 body does
    // not get JSON-decoded. Every other DELETE endpoint in this
    // crate follows the same pattern (see `crf::annotation::delete`,
    // `crf::form::delete`, `domain_model::version::delete`, …).
    // Routing through `request::<Value>` would call
    // `serde_json::from_slice::<Value>(b"")` on the empty body and
    // return `decode_failed: EOF while parsing a value at line 1
    // column 0`, even though the server-side delete succeeded.
    let _ = c
        .request_bytes(
            reqwest::Method::DELETE,
            &format!("/api/mission/{mission_id}/assignee/{assignee_id}"),
            None::<&()>,
        )
        .await?;
    Ok(())
}

pub async fn create_mission(
    c: &HttpClient,
    body: CreateMissionRequest,
) -> Result<MissionViewResponse, ApiError> {
    c.request(reqwest::Method::POST, "/api/mission", Some(&body))
        .await
}

/// `POST /api/mission/batch` — create several missions that share one
/// project and one kind.
///
/// The batch is atomic: either every code lands or none of them does, and
/// a code that is already taken is refused.
pub async fn batch_create_missions(
    c: &HttpClient,
    body: BatchCreateMissionsRequest,
) -> Result<Vec<MissionViewResponse>, ApiError> {
    let resp: MissionListResponse = c
        .request(reqwest::Method::POST, "/api/mission/batch", Some(&body))
        .await?;
    Ok(resp.missions)
}

/// `DELETE /api/mission/{id}` — remove a mission.
///
/// The mission's assignees go with it. The server answers 204 No
/// Content, so the empty body is not read as JSON.
pub async fn delete(c: &HttpClient, id: i64) -> Result<(), ApiError> {
    let _ = c
        .request_bytes(
            reqwest::Method::DELETE,
            &format!("/api/mission/{id}"),
            None::<&()>,
        )
        .await?;
    Ok(())
}

// ===========================================================================
// Mission-issue HTTP adapters. Server endpoints (mounted at /api/mission):
//   GET    /by-mission/{mission_id}/issues?state=opened|closed
//   POST   /by-mission/{mission_id}/issues
//   PATCH  /issues/{issue_id}/state?state=closed|opened  (empty body)
//   PATCH  /issues/{issue_id}/description
//   POST   /issues/{issue_id}/comments
//
// State-flip uses the `?state=` QUERY parameter (not body) — matches the
// as-built server, which deviates from the 2026-09-20 spec's "body
// {state:closed}" plan. See spec §"URL → Tauri command → server route".
// ===========================================================================

pub async fn list_issues_by_mission(
    c: &HttpClient,
    mission_id: i64,
    state: Option<IssueState>,
) -> Result<Vec<IssueViewResponse>, ApiError> {
    let mut url = format!("/api/mission/by-mission/{mission_id}/issues");
    if let Some(s) = state {
        let state_str = serde_json::to_string(&s)
            .map_err(|e| ApiError::Parse {
                message: e.to_string(),
            })?
            .trim_matches('"')
            .to_string();
        url.push_str("?state=");
        url.push_str(&state_str);
    }
    let resp: IssueListResponse = c.request(reqwest::Method::GET, &url, None::<&()>).await?;
    Ok(resp.issues)
}

pub async fn create_issue(
    c: &HttpClient,
    mission_id: i64,
    body: CreateIssueRequest,
) -> Result<IssueViewResponse, ApiError> {
    c.request(
        reqwest::Method::POST,
        &format!("/api/mission/by-mission/{mission_id}/issues"),
        Some(&body),
    )
    .await
}

pub async fn patch_issue_state(
    c: &HttpClient,
    issue_id: i64,
    target: IssueState,
) -> Result<IssueViewResponse, ApiError> {
    let state_str = serde_json::to_string(&target)
        .map_err(|e| ApiError::Parse {
            message: e.to_string(),
        })?
        .trim_matches('"')
        .to_string();
    let url = format!("/api/mission/issues/{issue_id}/state?state={state_str}");
    // Empty body — matches the server's `PatchIssueStateRequest {}`.
    let body = PatchIssueStateRequest {};
    c.request(reqwest::Method::PATCH, &url, Some(&body)).await
}

pub async fn update_issue_description(
    c: &HttpClient,
    issue_id: i64,
    body: UpdateIssueDescriptionRequest,
) -> Result<IssueViewResponse, ApiError> {
    c.request(
        reqwest::Method::PATCH,
        &format!("/api/mission/issues/{issue_id}/description"),
        Some(&body),
    )
    .await
}

pub async fn append_comment(
    c: &HttpClient,
    issue_id: i64,
    body: AppendCommentRequest,
) -> Result<IssueViewResponse, ApiError> {
    c.request(
        reqwest::Method::POST,
        &format!("/api/mission/issues/{issue_id}/comments"),
        Some(&body),
    )
    .await
}

#[cfg(test)]
mod tests {
    //! Unit tests for serde shape only. The HTTP adapter round-trips
    //! are covered by the command tests in `commands/mission.rs`.
    //!
    //! The `remove_assignee_204_no_body` test below is the one
    //! exception: it round-trips the HTTP adapter against a wiremock
    //! server returning 204 No Content, because that exact failure
    //! mode (`decode_failed: EOF while parsing a value`) only
    //! manifests in the HTTP layer, not in serde.

    use super::*;
    use crate::http::client::{HttpClient, MemoryStore, TokenStore};
    use std::sync::Arc;
    use wiremock::matchers::{body_json, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn remove_assignee_204_no_body() {
        // The server returns 204 No Content (empty body). The adapter
        // must NOT try to JSON-decode the empty bytes — every other
        // DELETE endpoint in the codebase uses `request_bytes` +
        // `let _ = ...; Ok(())` for exactly this reason. `remove_assignee`
        // was an outlier that used `request::<Value>`, which fails
        // with `decode_failed: EOF while parsing a value at line 1
        // column 0` on an empty body even though the DELETE
        // succeeded server-side.
        let server = MockServer::start().await;
        let store = Arc::new(MemoryStore::default());
        store.set_access_token("AT").await.unwrap();
        let m = Mock::given(method("DELETE"))
            .and(path("/api/mission/7/assignee/100"))
            .and(header("authorization", "Bearer AT"))
            .respond_with(ResponseTemplate::new(204));
        server.register(m).await;
        let c = HttpClient::new(server.uri(), store);

        let result = remove_assignee(&c, 7, 100).await;
        assert!(
            result.is_ok(),
            "remove_assignee must succeed on 204; got {result:?}"
        );
    }

    #[tokio::test]
    async fn delete_mission_204_no_body() {
        // Deleting a mission answers 204 No Content, and an empty body
        // must not be read as JSON.
        let server = MockServer::start().await;
        let store = Arc::new(MemoryStore::default());
        store.set_access_token("AT").await.unwrap();
        let m = Mock::given(method("DELETE"))
            .and(path("/api/mission/7"))
            .and(header("authorization", "Bearer AT"))
            .respond_with(ResponseTemplate::new(204));
        server.register(m).await;
        let c = HttpClient::new(server.uri(), store);

        let result = delete(&c, 7).await;
        assert!(
            result.is_ok(),
            "delete_mission must succeed on 204; got {result:?}"
        );
    }

    #[test]
    fn mission_kind_serializes_snake_case() {
        assert_eq!(serde_json::to_string(&MissionKind::Crf).unwrap(), "\"crf\"");
        assert_eq!(
            serde_json::to_string(&MissionKind::SdtmSpec).unwrap(),
            "\"sdtm_spec\""
        );
        assert_eq!(
            serde_json::to_string(&MissionKind::SdtmProgramming).unwrap(),
            "\"sdtm_programming\""
        );
        assert_eq!(
            serde_json::to_string(&MissionKind::AdamSpec).unwrap(),
            "\"adam_spec\""
        );
        assert_eq!(
            serde_json::to_string(&MissionKind::AdamProgramming).unwrap(),
            "\"adam_programming\""
        );
        assert_eq!(serde_json::to_string(&MissionKind::Tfl).unwrap(), "\"tfl\"");
    }

    #[test]
    fn mission_kind_parses_back_from_its_written_code() {
        for (kind, code) in [
            (MissionKind::Crf, "crf"),
            (MissionKind::SdtmSpec, "sdtm_spec"),
            (MissionKind::SdtmProgramming, "sdtm_programming"),
            (MissionKind::AdamSpec, "adam_spec"),
            (MissionKind::AdamProgramming, "adam_programming"),
            (MissionKind::Tfl, "tfl"),
        ] {
            let written = serde_json::to_string(&kind).unwrap();
            assert_eq!(written, format!("\"{code}\""));
            assert_eq!(
                serde_json::from_str::<MissionKind>(&written).unwrap(),
                kind,
                "what is written is what is read back"
            );
        }
    }

    #[test]
    fn mission_kind_does_not_parse_the_retired_plain_kinds() {
        assert!(serde_json::from_str::<MissionKind>("\"sdtm\"").is_err());
        assert!(serde_json::from_str::<MissionKind>("\"adam\"").is_err());
    }

    #[test]
    fn mission_role_serializes_snake_case() {
        assert_eq!(serde_json::to_string(&MissionRole::Dev).unwrap(), "\"dev\"");
        assert_eq!(serde_json::to_string(&MissionRole::Qc).unwrap(), "\"qc\"");
    }

    #[test]
    fn create_mission_request_round_trips() {
        let body = CreateMissionRequest {
            project_code: "p1".into(),
            mission_kind: MissionKind::Crf,
            mission_code: "AE".into(),
            mission_description: Some("Build the AE form".into()),
            assignees: vec![AssigneeDataArg {
                user_code: "u1".into(),
                role: MissionRole::Dev,
            }],
        };
        let j = serde_json::to_string(&body).unwrap();
        assert!(j.contains("\"projectCode\":\"p1\""));
        assert!(j.contains("\"missionKind\":\"crf\""));
        assert!(j.contains("\"missionCode\":\"AE\""));
        assert!(j.contains("\"userCode\":\"u1\""));
        assert!(j.contains("\"role\":\"dev\""));
        let parsed: CreateMissionRequest = serde_json::from_str(&j).unwrap();
        assert_eq!(parsed, body);
    }

    #[test]
    fn mission_view_response_parses_full_wire_shape() {
        let j = r#"{
            "id": 42,
            "projectCode": "p1",
            "missionKind": "crf",
            "missionCode": "AE",
            "assignees": [
                {
                    "id": 7,
                    "userCode": "u1",
                    "role": "qc",
                    "createdAt": "2026-01-01T00:00:00Z",
                    "updatedAt": "2026-01-01T00:00:00Z"
                }
            ],
            "createdAt": "2026-01-01T00:00:00Z",
            "updatedAt": "2026-01-01T00:00:00Z"
        }"#;
        let m: MissionViewResponse = serde_json::from_str(j).unwrap();
        assert_eq!(m.id, 42);
        assert_eq!(m.mission_kind, MissionKind::Crf);
        assert_eq!(m.assignees.len(), 1);
        assert_eq!(m.assignees[0].role, MissionRole::Qc);
    }

    #[test]
    fn mission_view_response_reads_the_description() {
        // A mission's description is free text saying what the mission is
        // for. The server always sends the key: `null` when the mission
        // has none, so the absence reads as an absence and not as an
        // empty string.
        let with = r#"{
            "id": 42,
            "projectCode": "p1",
            "missionKind": "crf",
            "missionCode": "AE",
            "missionDescription": "Build the AE form",
            "assignees": [],
            "createdAt": "2026-01-01T00:00:00Z",
            "updatedAt": "2026-01-01T00:00:00Z"
        }"#;
        let m: MissionViewResponse = serde_json::from_str(with).unwrap();
        assert_eq!(m.mission_description.as_deref(), Some("Build the AE form"));

        let without = r#"{
            "id": 42,
            "projectCode": "p1",
            "missionKind": "crf",
            "missionCode": "AE",
            "missionDescription": null,
            "assignees": [],
            "createdAt": "2026-01-01T00:00:00Z",
            "updatedAt": "2026-01-01T00:00:00Z"
        }"#;
        let m: MissionViewResponse = serde_json::from_str(without).unwrap();
        assert_eq!(m.mission_description, None);
    }

    #[test]
    fn mission_view_response_parses_when_the_description_is_absent() {
        // The desktop and the server are versioned separately, and a
        // server that has not learned the description yet should not cost
        // the reader the whole list.
        let j = r#"{
            "id": 42,
            "projectCode": "p1",
            "missionKind": "crf",
            "missionCode": "AE",
            "assignees": [],
            "createdAt": "2026-01-01T00:00:00Z",
            "updatedAt": "2026-01-01T00:00:00Z"
        }"#;
        let m: MissionViewResponse = serde_json::from_str(j).unwrap();
        assert_eq!(m.mission_description, None);
    }

    #[tokio::test]
    async fn create_mission_sends_the_description_the_leader_wrote() {
        // A mission's description is written when the mission is created,
        // so the create body carries it.
        let server = MockServer::start().await;
        let store = Arc::new(MemoryStore::default());
        store.set_access_token("AT").await.unwrap();
        let m = Mock::given(method("POST"))
            .and(path("/api/mission"))
            .and(body_json(serde_json::json!({
                "projectCode": "p1",
                "missionKind": "crf",
                "missionCode": "AE",
                "missionDescription": "Build the AE form",
                "assignees": [],
            })))
            .respond_with(ResponseTemplate::new(201).set_body_json(serde_json::json!({
                "id": 1,
                "projectCode": "p1",
                "missionKind": "crf",
                "missionCode": "AE",
                "missionDescription": "Build the AE form",
                "assignees": [],
                "createdAt": "2026-01-01T00:00:00Z",
                "updatedAt": "2026-01-01T00:00:00Z",
            })));
        server.register(m).await;
        let c = HttpClient::new(server.uri(), store);

        let result = create_mission(
            &c,
            CreateMissionRequest {
                project_code: "p1".into(),
                mission_kind: MissionKind::Crf,
                mission_code: "AE".into(),
                mission_description: Some("Build the AE form".into()),
                assignees: vec![],
            },
        )
        .await;

        assert!(
            result.is_ok(),
            "create_mission must send the description; got {result:?}"
        );
    }

    #[tokio::test]
    async fn batch_create_sends_the_missions_the_server_accepts() {
        // The server's batch body is a list of missions, each with its
        // own code and its own optional description. The codes-only body
        // it used to take is refused with a 422, and the desktop was
        // still sending it — so the handover that makes the missing
        // missions failed outright.
        let server = MockServer::start().await;
        let store = Arc::new(MemoryStore::default());
        store.set_access_token("AT").await.unwrap();
        let m = Mock::given(method("POST"))
            .and(path("/api/mission/batch"))
            .and(body_json(serde_json::json!({
                "projectCode": "p1",
                "missionKind": "crf",
                "missions": [
                    { "missionCode": "AE", "missionDescription": null },
                    { "missionCode": "DM", "missionDescription": "Build the data model" },
                ],
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "missions": [],
            })));
        server.register(m).await;
        let c = HttpClient::new(server.uri(), store);

        let result = batch_create_missions(
            &c,
            BatchCreateMissionsRequest {
                project_code: "p1".into(),
                mission_kind: MissionKind::Crf,
                missions: vec![
                    BatchMissionRequest {
                        mission_code: "AE".into(),
                        mission_description: None,
                    },
                    BatchMissionRequest {
                        mission_code: "DM".into(),
                        mission_description: Some("Build the data model".into()),
                    },
                ],
            },
        )
        .await;

        assert!(
            result.is_ok(),
            "batch_create_missions must send the body the server accepts; got {result:?}"
        );
    }

    #[test]
    fn issue_state_serializes_snake_case() {
        assert_eq!(
            serde_json::to_string(&IssueState::Opened).unwrap(),
            "\"opened\""
        );
        assert_eq!(
            serde_json::to_string(&IssueState::Closed).unwrap(),
            "\"closed\""
        );
    }

    #[test]
    fn issue_view_response_parses_full_wire_shape() {
        let j = r#"{
            "id": 7,
            "missionId": 10,
            "targetItem": "AE",
            "issuer": "carol",
            "description": "Missing CRF row in AE form",
            "state": "opened",
            "comments": [
                {
                    "user": "bob",
                    "content": "will fix by EOD",
                    "createdAt": "2026-01-01T00:00:00Z"
                }
            ],
            "createdAt": "2026-01-01T00:00:00Z",
            "updatedAt": "2026-01-01T00:00:00Z"
        }"#;
        let issue: IssueViewResponse = serde_json::from_str(j).unwrap();
        assert_eq!(issue.id, 7);
        assert_eq!(issue.state, IssueState::Opened);
        assert_eq!(issue.target_item.as_deref(), Some("AE"));
        assert_eq!(issue.comments.len(), 1);
        assert_eq!(issue.comments[0].user, "bob");
    }
}
