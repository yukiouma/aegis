//! HTTP handlers for the workload namespace.
//!
//! Each handler is a thin adapter that:
//! 1. Translates the wire DTO (from [`crate::transport::http::dto`])
//!    into an apis DTO.
//! 2. Calls the corresponding [`apis::workload::WorkloadService`]
//!    method on [`crate::state::AppState`].
//! 3. Translates the apis response back into a wire DTO.
//!
//! `WorkloadApiError` is funnelled through [`ApiError::from`] so the
//! route returns `Result<Json<T>, ApiError>` and the error mapping in
//! [`error`](crate::transport::http::error) does the rest.

use axum::Json;
use axum::extract::State;

use crate::state::AppState;
use crate::transport::http::auth::middleware::AuthClaims;
use crate::transport::http::dto;
use crate::transport::http::error::ApiError;

/// `GET /api/workload` — the workload of every user who is carrying
/// something.
///
/// The handler asks the port for the rows and wraps them in
/// [`dto::WorkloadListResponse`] so future pagination metadata can
/// land without breaking the wire shape.
///
/// The route is **not** gated on the account role: it asks for a
/// signed-in caller and nothing more. The page this feeds is an
/// administrative one, and the desktop keeps it that way — the
/// Management section is only in the sidebar for an administrator or a
/// root user, and the route under it turns anybody else away before
/// the page renders. The server does not repeat the check, so the
/// consequence is that any signed-in caller who can reach the
/// application can read the whole system's workload. The test below
/// says so out loud, so the decision is visible where the code is.
#[utoipa::path(
    get, path = "/", tag = "workload",
    operation_id = "workload_list",
    responses(
        (status = 200, description = "Workload of every user carrying something", body = dto::WorkloadListResponse),
        (status = 401, description = "Missing / invalid token", body = crate::transport::http::error::ErrorBody),
        (status = 500, description = "Repository failure", body = crate::transport::http::error::ErrorBody),
    ),
    security(("BearerAuth" = [])),
)]
pub async fn list(
    State(state): State<AppState>,
    _claims: AuthClaims,
) -> Result<Json<dto::WorkloadListResponse>, ApiError> {
    let views = state.workload.list().await?;
    let users = views.into_iter().map(Into::into).collect();
    Ok(Json(dto::WorkloadListResponse { users }))
}

#[cfg(test)]
mod tests {
    //! Tests for the workload handler.
    //!
    //! `MockWorkloadService` and `MockAuth` are configurable fakes;
    //! each test sets the relevant fields and asserts the response
    //! status / body.

    use super::*;
    use async_trait::async_trait;
    use axum::Router;
    use axum::body::Body;
    use axum::http::{Request, StatusCode as AxStatus};
    use axum::routing::get;
    use std::sync::Arc;
    use tower::ServiceExt;

    use crate::state::test_support::{
        NullAgentConversationService, NullAgentCredentialService, NullAgentCustomAgentService,
        NullAgentMissionService, NullAgentRegisteredToolService, NullCrfService,
        NullDomainModelService, NullMissionService, NullSdtmProjectService, NullStructureService,
        NullTerminologyService, NullWorkloadService,
    };

    use apis::auth::{AuthApiError, AuthService, VerifyRequest};

    /// A workload port that hands over a fixed answer.
    #[derive(Clone)]
    pub struct MockWorkloadService {
        pub views: Vec<apis::workload::WorkloadView>,
    }

    #[async_trait]
    impl apis::workload::WorkloadService for MockWorkloadService {
        async fn list(
            &self,
        ) -> Result<Vec<apis::workload::WorkloadView>, apis::workload::WorkloadApiError> {
            Ok(self.views.clone())
        }
    }

    /// An auth port that accepts every token, with a configurable
    /// account role for the caller.
    pub struct MockAuth {
        pub role: apis::user::Role,
    }

    #[async_trait]
    impl AuthService for MockAuth {
        async fn login_with_password(
            &self,
            _req: apis::auth::LoginWithPasswordRequest,
        ) -> Result<apis::auth::TokenPair, AuthApiError> {
            unimplemented!()
        }
        async fn login_with_domain_user_info(
            &self,
            _req: apis::auth::LoginWithDomainUserInfoRequest,
        ) -> Result<apis::auth::TokenPair, AuthApiError> {
            unimplemented!()
        }
        async fn verify(
            &self,
            _req: VerifyRequest,
        ) -> Result<apis::auth::AuthClaims, AuthApiError> {
            Ok(apis::auth::AuthClaims {
                code: "u1".into(),
                role: self.role,
                token_version: 0,
            })
        }
        async fn refresh(
            &self,
            _req: apis::auth::RefreshRequest,
        ) -> Result<apis::auth::RefreshResponse, AuthApiError> {
            unimplemented!()
        }
        async fn logout(
            &self,
            _req: apis::auth::LogoutRequest,
        ) -> Result<apis::auth::LogoutResponse, AuthApiError> {
            unimplemented!()
        }
        async fn register_user(
            &self,
            _req: apis::auth::RegisterUserRequest,
        ) -> Result<apis::auth::RegisterUserResponse, AuthApiError> {
            unimplemented!()
        }
        async fn find_user_credential_by_code(
            &self,
            _code: &str,
        ) -> Result<apis::auth::UserCredentialView, AuthApiError> {
            unimplemented!()
        }
        async fn create_user_credential(
            &self,
            _req: apis::auth::CreateUserCredentialRequest,
        ) -> Result<apis::auth::UserCredentialView, AuthApiError> {
            unimplemented!()
        }
        async fn update_user_credential(
            &self,
            _req: apis::auth::UpdateUserCredentialRequest,
        ) -> Result<apis::auth::UserCredentialView, AuthApiError> {
            unimplemented!()
        }
        async fn remove_user_credential(
            &self,
            _code: &str,
        ) -> Result<apis::auth::RemoveUserCredentialResponse, AuthApiError> {
            unimplemented!()
        }
    }

    fn sample_view(
        code: &str,
        name: &str,
        mission: i64,
        leader: i64,
    ) -> apis::workload::WorkloadView {
        apis::workload::WorkloadView {
            user_code: code.to_string(),
            user_name: name.to_string(),
            mission_workload: mission,
            leader_workload: leader,
        }
    }

    /// Build an `AppState` from the supplied mocks.
    pub fn test_state(workload: MockWorkloadService, role: apis::user::Role) -> AppState {
        AppState {
            auth: Arc::new(MockAuth { role }) as Arc<dyn AuthService>,
            user: Arc::new(crate::state::test_support::NullUserService)
                as Arc<dyn apis::user::UserService>,
            project: Arc::new(crate::state::test_support::NullProjectService)
                as Arc<dyn apis::project::ProjectService>,
            terminology: Arc::new(NullTerminologyService)
                as Arc<dyn apis::terminology::TerminologyService>,
            domain_model: Arc::new(NullDomainModelService)
                as Arc<dyn apis::domain_model::DomainModelService>,
            mission: Arc::new(NullMissionService) as Arc<dyn apis::mission::MissionService>,
            crf: Arc::new(NullCrfService) as Arc<dyn apis::crf::CrfService>,
            sdtm_project: Arc::new(NullSdtmProjectService)
                as Arc<dyn apis::sdtm_project::SdtmProjectService>,
            structures: Arc::new(NullStructureService)
                as Arc<dyn apis::structures::StructureService>,
            workload: Arc::new(workload) as Arc<dyn apis::workload::WorkloadService>,
            agent_conversations: Arc::new(NullAgentConversationService)
                as Arc<dyn apis::agent::ConversationService>,
            agent_credentials: Arc::new(NullAgentCredentialService)
                as Arc<dyn apis::agent::CredentialService>,
            agent_custom_agents: Arc::new(NullAgentCustomAgentService)
                as Arc<dyn apis::agent::CustomAgentService>,
            agent_registered_tools: Arc::new(NullAgentRegisteredToolService)
                as Arc<dyn apis::agent::RegisteredToolService>,
            agent_missions: Arc::new(NullAgentMissionService)
                as Arc<dyn apis::agent::AgentMissionService>,
            log_ingestor: crate::state::test_support::unused_log_ingestor(),
        }
    }

    /// The null doubles the `AppState` needs but the workload handler
    /// never touches.
    #[allow(dead_code)]
    fn _unused_null_doubles() {
        let _ = NullWorkloadService;
    }

    /// Build a router that mounts the handler at the `/api/workload`
    /// prefix (matching the production nest path).
    pub fn app(state: AppState) -> Router {
        Router::new()
            .route("/api/workload", get(list))
            .with_state(state)
    }

    /// Decode a response into (status, JSON body) for assertions.
    pub async fn read_json(response: axum::response::Response) -> (AxStatus, serde_json::Value) {
        let status = response.status();
        let body = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        let value = serde_json::from_slice(&body).unwrap_or(serde_json::Value::Null);
        (status, value)
    }

    #[tokio::test]
    async fn the_workload_is_answered_to_an_administrator() {
        let state = test_state(
            MockWorkloadService {
                views: vec![
                    sample_view("u1", "Alice", 3, 1),
                    sample_view("u2", "Bob", 0, 2),
                ],
            },
            apis::user::Role::Admin,
        );
        let app = app(state);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/workload")
                    .header("authorization", "Bearer t")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        let (status, body) = read_json(response).await;
        assert_eq!(status, AxStatus::OK);
        assert_eq!(body["users"].as_array().expect("users array").len(), 2);
        assert_eq!(body["users"][0]["userCode"], "u1");
        assert_eq!(body["users"][0]["userName"], "Alice");
        assert_eq!(body["users"][0]["missionWorkload"], 3);
        assert_eq!(body["users"][0]["leaderWorkload"], 1);
        assert_eq!(body["users"][1]["leaderWorkload"], 2);
    }

    #[tokio::test]
    async fn a_general_caller_is_answered_too() {
        // The endpoint is deliberately not gated on the account role:
        // the desktop keeps the page to administrators and roots, and
        // the server does not repeat the check. This test is where that
        // decision is written down.
        let state = test_state(
            MockWorkloadService {
                views: vec![sample_view("u1", "Alice", 3, 1)],
            },
            apis::user::Role::General,
        );
        let app = app(state);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/workload")
                    .header("authorization", "Bearer t")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        let (status, _body) = read_json(response).await;
        assert_eq!(status, AxStatus::OK);
    }

    #[tokio::test]
    async fn a_caller_without_a_token_is_refused() {
        let state = test_state(
            MockWorkloadService { views: vec![] },
            apis::user::Role::Admin,
        );
        let app = app(state);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/workload")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        let (status, _body) = read_json(response).await;
        assert_eq!(status, AxStatus::UNAUTHORIZED);
    }
}
