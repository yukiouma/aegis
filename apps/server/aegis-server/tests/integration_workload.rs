//! Live-DB end-to-end test for the workload HTTP surface.
//!
//! These tests exercise the full `axum` router —
//! `transport::http::router` — against a real Postgres, with the real
//! `WorkloadUsecase` / `WorkloadRepo` stack behind the
//! `apis::workload::WorkloadService` port. They are deliberately
//! marked `#[ignore]` so they do not run as part of the default
//! `cargo test`; a developer (or CI lane that targets a sidecar
//! database) runs them with
//! `cargo test --test integration_workload -- --ignored`.
//!
//! The schema is brought up via `sqlx::migrate!` against the migration
//! directories of the five crates the workload reads — the user, auth,
//! mission, crf and project crates. The fixtures are seeded through
//! raw SQL, because the only way to set up a mission whose form is or
//! is not in the active CRF version is to write the rows directly.

#![cfg(test)]

use std::sync::Arc;
use std::time::Duration;

use argon2::password_hash::SaltString;
use argon2::{Argon2, PasswordHasher};
use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode as AxStatus};
use rand_core::OsRng;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

use aegis_server::state::AppState;
use aegis_server::state::test_support::{
    NullAgentConversationService, NullAgentCredentialService, NullAgentCustomAgentService,
    NullAgentMissionService, NullAgentRegisteredToolService, NullCrfService,
    NullDomainModelService, NullMissionService, NullSdtmProjectService, NullStructureService,
    NullTerminologyService,
};
use aegis_server::transport::http::router as http_router;
use apis::auth::AuthService;
use apis::user::UserService;
use auth::{
    AuthServiceImpl, AuthUsecase, AuthUsecaseConfig, DomainIdentityRepo, InMemoryTokenVersionCache,
    TokenVersionCache, UserCredentialsRepo, UserServiceImpl as AuthUserServiceImpl,
};
use user::{UserRepo, UserServiceImpl, UserUsecase};
use workload::{WorkloadRepo, WorkloadServiceImpl, WorkloadUsecase};

/// Fixed test password. The matching Argon2 hash is seeded into
/// `auth_user_credentials.password_hash` for the fixture users.
const SEED_PASSWORD: &str = "correct horse battery staple";

/// Fixed signing key bytes (32 zero bytes). HS256 only requires the
/// key to be 32+ bytes; predictable entropy is fine for a local test
/// database.
fn signing_key() -> Vec<u8> {
    vec![0u8; 32]
}

/// Build a fresh `PgPool` from `AEGIS_TEST_DATABASE_URL`.
async fn pool_or_skip() -> PgPool {
    let _ = dotenvy::dotenv();
    let url = std::env::var("AEGIS_TEST_DATABASE_URL").unwrap_or_else(|_| {
        panic!(
            "AEGIS_TEST_DATABASE_URL must be set (or present in .env at the workspace root) \
             to run --ignored tests"
        )
    });
    sqlx::PgPool::connect(&url)
        .await
        .expect("connect to PostgreSQL via AEGIS_TEST_DATABASE_URL")
}

/// Run the migrations of the five crates the workload reads.
///
/// The cleanup is destructive on purpose, and it follows the
/// convention every per-crate live-DB test in the workspace uses: the
/// tables *and* the `_sqlx_migrations` bookkeeping are dropped first.
/// The bookkeeping table is shared with those suites, so a version
/// left behind by another crate's migration set would fail the
/// version check with `VersionMissing` and the migration would never
/// run.
async fn run_migrations(pool: &PgPool) {
    for statement in [
        "DROP TABLE IF EXISTS assignees CASCADE",
        "DROP TABLE IF EXISTS missions CASCADE",
        "DROP TABLE IF EXISTS mission_issues CASCADE",
        "DROP TABLE IF EXISTS mission_agent_notes CASCADE",
        "DROP TABLE IF EXISTS crf_forms CASCADE",
        "DROP TABLE IF EXISTS crf_versions CASCADE",
        "DROP TABLE IF EXISTS project_members CASCADE",
        "DROP TABLE IF EXISTS project_branches CASCADE",
        "DROP TABLE IF EXISTS projects CASCADE",
        "DROP TABLE IF EXISTS auth_user_credentials CASCADE",
        "DROP TABLE IF EXISTS auth_user_domain_identities CASCADE",
        "DROP TABLE IF EXISTS users CASCADE",
        "DROP TABLE IF EXISTS _sqlx_migrations CASCADE",
    ] {
        sqlx::query(statement)
            .execute(pool)
            .await
            .unwrap_or_else(|e| panic!("run {statement}: {e}"));
    }

    // Five crates' migration sets share the one `_sqlx_migrations`
    // table, so each migrator has to tolerate the versions it does
    // not know about — otherwise the second one fails the version
    // check with `VersionMissing` on the first one's version.
    let mut user_migrations = sqlx::migrate!("../../../lib/crates/user/migrations");
    user_migrations.set_ignore_missing(true);
    user_migrations
        .run(pool)
        .await
        .expect("run user migrations");

    let mut auth_migrations = sqlx::migrate!("../../../lib/crates/auth/migrations");
    auth_migrations.set_ignore_missing(true);
    auth_migrations
        .run(pool)
        .await
        .expect("run auth migrations");

    let mut mission_migrations = sqlx::migrate!("../../../lib/crates/mission/migrations");
    mission_migrations.set_ignore_missing(true);
    mission_migrations
        .run(pool)
        .await
        .expect("run mission migrations");

    let mut crf_migrations = sqlx::migrate!("../../../lib/crates/crf/migrations");
    crf_migrations.set_ignore_missing(true);
    crf_migrations.run(pool).await.expect("run crf migrations");

    let mut project_migrations = sqlx::migrate!("../../../lib/crates/project/migrations");
    project_migrations.set_ignore_missing(true);
    project_migrations
        .run(pool)
        .await
        .expect("run project migrations");
}

/// Insert a fresh user + credential row into the test database and
/// return the user's code. The code is unique per call so
/// back-to-back runs cannot collide.
async fn seed_user(pool: &PgPool, code: &str, role: &str) {
    sqlx::query("INSERT INTO users (code, name, role, active) VALUES ($1, $2, $3, TRUE)")
        .bind(code)
        .bind(format!("Integration {code}"))
        .bind(role)
        .execute(pool)
        .await
        .expect("insert users row");

    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(SEED_PASSWORD.as_bytes(), &salt)
        .expect("hash seed password")
        .to_string();

    sqlx::query(
        "INSERT INTO auth_user_credentials (code, password_hash, token_version) \
         VALUES ($1, $2, 1)",
    )
    .bind(code)
    .bind(hash)
    .execute(pool)
    .await
    .expect("insert auth_user_credentials row");
}

/// A code that is unique to this run.
fn unique_code(prefix: &str) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{prefix}-{nanos:x}-{count}")
}

/// Seed a project. Returns the project's id.
async fn seed_project(pool: &PgPool, code: &str) -> i32 {
    sqlx::query_scalar(
        "INSERT INTO projects (code, description, active) VALUES ($1, '', TRUE) RETURNING id",
    )
    .bind(code)
    .fetch_one(pool)
    .await
    .expect("insert projects row")
}

/// Seed a project team row.
async fn seed_team_member(
    pool: &PgPool,
    project_id: i32,
    team_type: &str,
    role_type: &str,
    user_code: &str,
) {
    sqlx::query(
        "INSERT INTO project_members (project_id, team_type, role_type, user_code) \
         VALUES ($1, $2, $3, $4)",
    )
    .bind(project_id)
    .bind(team_type)
    .bind(role_type)
    .bind(user_code)
    .execute(pool)
    .await
    .expect("insert project_members row");
}

/// Seed a CRF version. Returns the version's id.
async fn seed_crf_version(pool: &PgPool, project_code: &str, name: &str, active: bool) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO crf_versions (project_code, name, active) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(project_code)
    .bind(name)
    .bind(active)
    .fetch_one(pool)
    .await
    .expect("insert crf_versions row")
}

/// Seed a CRF form.
async fn seed_crf_form(pool: &PgPool, version_id: i64, code: &str, approved: bool) {
    sqlx::query("INSERT INTO crf_forms (version_id, code, name, approved) VALUES ($1, $2, $3, $4)")
        .bind(version_id)
        .bind(code)
        .bind(format!("Form {code}"))
        .bind(approved)
        .execute(pool)
        .await
        .expect("insert crf_forms row");
}

/// Seed a mission. Returns the mission's id.
async fn seed_mission(pool: &PgPool, project_code: &str, kind: &str, code: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO missions (project_code, mission_kind, mission_code) \
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(project_code)
    .bind(kind)
    .bind(code)
    .fetch_one(pool)
    .await
    .expect("insert missions row")
}

/// Seed an assignee on a mission.
async fn seed_assignee(pool: &PgPool, mission_id: i64, user_code: &str, role: &str) {
    sqlx::query("INSERT INTO assignees (mission_id, user_code, role) VALUES ($1, $2, $3)")
        .bind(mission_id)
        .bind(user_code)
        .bind(role)
        .execute(pool)
        .await
        .expect("insert assignees row");
}

/// Build the `AppState` + `Router` wired against the real Postgres
/// repos. Mirrors the wiring in `run.rs` so the test exercises the
/// same code path the binary does.
fn build_app(pool: PgPool) -> Router {
    let cache: Arc<dyn TokenVersionCache> = Arc::new(InMemoryTokenVersionCache::new());

    let credentials = UserCredentialsRepo::new(pool.clone());
    let identities = DomainIdentityRepo::new(pool.clone());

    let user_repo = UserRepo::new(pool.clone());
    let user_usecase = UserUsecase::new(user_repo);
    let apis_user: Arc<dyn UserService> = Arc::new(UserServiceImpl::new(user_usecase));
    let auth_user: Arc<dyn auth::UserService> =
        Arc::new(AuthUserServiceImpl::new(apis_user.clone()));

    let auth_usecase = AuthUsecase::new(AuthUsecaseConfig {
        credentials,
        identities,
        user_service: auth_user,
        cache,
        signing_key: signing_key(),
        access_ttl: Duration::from_secs(900),
        refresh_ttl: Duration::from_secs(3600),
        allow_domains: vec!["aegis.local".to_string()],
    });
    let auth = Arc::new(AuthServiceImpl::new(auth_usecase)) as Arc<dyn AuthService>;

    // The workload crate reads the mission, crf, project and user
    // crates' tables directly, so it needs nothing but the pool.
    let workload_repo = WorkloadRepo::new(pool.clone());
    let workload_usecase = WorkloadUsecase::new(workload_repo);
    let workload = Arc::new(WorkloadServiceImpl::new(workload_usecase))
        as Arc<dyn apis::workload::WorkloadService>;

    let state = AppState {
        auth,
        user: apis_user,
        project: Arc::new(aegis_server::state::test_support::NullProjectService)
            as Arc<dyn apis::project::ProjectService>,
        terminology: Arc::new(NullTerminologyService)
            as Arc<dyn apis::terminology::TerminologyService>,
        domain_model: Arc::new(NullDomainModelService)
            as Arc<dyn apis::domain_model::DomainModelService>,
        mission: Arc::new(NullMissionService) as Arc<dyn apis::mission::MissionService>,
        crf: Arc::new(NullCrfService) as Arc<dyn apis::crf::CrfService>,
        sdtm_project: Arc::new(NullSdtmProjectService)
            as Arc<dyn apis::sdtm_project::SdtmProjectService>,
        structures: Arc::new(NullStructureService) as Arc<dyn apis::structures::StructureService>,
        workload,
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
        log_ingestor: aegis_server::state::test_support::unused_log_ingestor(),
    };

    http_router(state)
}

/// Send a request and decode the answer into (status, JSON body).
async fn send(app: Router, request: Request<Body>) -> (AxStatus, Value) {
    let response = app.oneshot(request).await.expect("router response");
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    (status, value)
}

/// Log in and return the access token.
async fn login(app: &Router, code: &str) -> String {
    let (status, body) = send(
        app.clone(),
        Request::builder()
            .method("POST")
            .uri("/api/auth/login")
            .header("content-type", "application/json")
            .body(Body::from(format!(
                r#"{{"code":"{code}","password":"{SEED_PASSWORD}"}}"#
            )))
            .unwrap(),
    )
    .await;
    assert_eq!(status, AxStatus::OK, "login body: {body}");
    body["accessToken"]
        .as_str()
        .expect("access_token present")
        .to_string()
}

/// Seed the workload fixtures: one project with an active CRF version
/// and a pending form, and one person who leads it and is assigned to
/// the mission that stands for that form.
async fn seed_workload(pool: &PgPool, tag: &str, person: &str) {
    let project_code = format!("WP-{tag}");
    let project_id = seed_project(pool, &project_code).await;

    let version_id = seed_crf_version(pool, &project_code, "active", true).await;
    seed_crf_form(pool, version_id, "WF01", false).await;

    let mission_id = seed_mission(pool, &project_code, "crf", "WF01").await;
    seed_assignee(pool, mission_id, person, "dev").await;

    seed_team_member(pool, project_id, "members", "leader", person).await;
}

#[tokio::test]
#[ignore = "requires a live Postgres; run with `cargo test -- --ignored`"]
async fn the_workload_is_answered_over_http() {
    let pool = pool_or_skip().await;
    run_migrations(&pool).await;

    let tag = unique_code("wl");
    let admin = format!("wl-admin-{tag}");
    seed_user(&pool, &admin, "admin").await;

    // The person who carries the workload.
    let carrier = format!("wl-carrier-{tag}");
    seed_user(&pool, &carrier, "general").await;
    seed_workload(&pool, &tag, &carrier).await;

    let app = build_app(pool.clone());
    let token = login(&app, &admin).await;

    let (status, body) = send(
        app.clone(),
        Request::builder()
            .uri("/api/workload")
            .header("authorization", format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap(),
    )
    .await;

    assert_eq!(status, AxStatus::OK, "body: {body}");

    let users = body["users"].as_array().expect("users array");
    assert_eq!(users.len(), 1, "only the carrier is carrying anything");
    assert_eq!(users[0]["userCode"], carrier);
    assert_eq!(users[0]["missionWorkload"], 1);
    assert_eq!(users[0]["leaderWorkload"], 1);
}

#[tokio::test]
#[ignore = "requires a live Postgres; run with `cargo test -- --ignored`"]
async fn a_general_caller_is_answered_over_http() {
    // The endpoint is not gated on the account role: the desktop keeps
    // the page to administrators and roots, and the server does not
    // repeat the check. This test is where that decision is written
    // down.
    let pool = pool_or_skip().await;
    run_migrations(&pool).await;

    let tag = unique_code("wl");
    let general = format!("wl-general-{tag}");
    seed_user(&pool, &general, "general").await;

    let app = build_app(pool.clone());
    let token = login(&app, &general).await;

    let (status, _body) = send(
        app.clone(),
        Request::builder()
            .uri("/api/workload")
            .header("authorization", format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap(),
    )
    .await;

    assert_eq!(status, AxStatus::OK);
}

#[tokio::test]
#[ignore = "requires a live Postgres; run with `cargo test -- --ignored`"]
async fn a_caller_without_a_token_is_refused_over_http() {
    let pool = pool_or_skip().await;
    run_migrations(&pool).await;

    let app = build_app(pool);

    let (status, _body) = send(
        app,
        Request::builder()
            .uri("/api/workload")
            .body(Body::empty())
            .unwrap(),
    )
    .await;

    assert_eq!(status, AxStatus::UNAUTHORIZED);
}
