//! The workload of every user in the system.
//!
//! Two kinds of work are counted for a person: the **mission
//! workload** — the CRF forms they are waiting on — and the **leader
//! workload** — the projects they lead. Only the people carrying
//! something are in the answer; the server filters the rest out.

use serde::{Deserialize, Serialize};

use super::client::HttpClient;
use super::dto::ApiError;

/// One person's workload, as the server reports it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkloadViewResponse {
    pub user_code: String,
    pub user_name: String,
    pub mission_workload: i64,
    pub leader_workload: i64,
}

/// The wire shape of `GET /api/workload`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkloadListResponse {
    pub users: Vec<WorkloadViewResponse>,
}

/// The workload of every user who is carrying something.
pub async fn list(c: &HttpClient) -> Result<Vec<WorkloadViewResponse>, ApiError> {
    let resp: WorkloadListResponse = c
        .request(reqwest::Method::GET, "/api/workload", None::<&()>)
        .await?;
    Ok(resp.users)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::super::client::{HttpClient, MemoryStore, TokenStore};

    #[tokio::test]
    async fn list_returns_the_workload_of_every_carrier() {
        let server = MockServer::start().await;
        let store = Arc::new(MemoryStore::default());
        store.set_access_token("AT").await.unwrap();
        store.set_refresh_token("RT").await.unwrap();
        server
            .register(
                Mock::given(method("GET"))
                    .and(path("/api/workload"))
                    .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                        "users": [
                            { "userCode": "u1", "userName": "Alice", "missionWorkload": 3, "leaderWorkload": 1 },
                            { "userCode": "u2", "userName": "Bob", "missionWorkload": 0, "leaderWorkload": 2 }
                        ]
                    }))),
            )
            .await;
        let c = HttpClient::new(server.uri(), store);
        let users = list(&c).await.unwrap();
        assert_eq!(users.len(), 2);
        assert_eq!(users[0].user_code, "u1");
        assert_eq!(users[0].user_name, "Alice");
        assert_eq!(users[0].mission_workload, 3);
        assert_eq!(users[0].leader_workload, 1);
        assert_eq!(users[1].user_code, "u2");
        assert_eq!(users[1].mission_workload, 0);
        assert_eq!(users[1].leader_workload, 2);
    }
}
