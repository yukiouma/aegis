//! Live-database integration tests for the PostgreSQL adapter.
//!
//! These tests connect to a real PostgreSQL server, apply the
//! migrations of the four crates whose tables the workload reads — the
//! mission, crf, project and user crates — and exercise the query
//! behind the workload of every user.
//!
//! They are `#[ignore]`-gated so that `cargo test -p workload` stays
//! green without a database; opt in with:
//!
//! ```text
//! cargo test -p workload -- --ignored
//! ```
//!
//! The connection URL is read from the `AEGIS_TEST_DATABASE_URL`
//! environment variable. If unset, the test loads `.env` from the
//! workspace root via `dotenvy` so the variable only needs to live in
//! the file once.
//!
//! All tests in this file require a live PostgreSQL. A failure to
//! connect is reported via a clear panic so the ignored-run output
//! does not look like a silent skip.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use sqlx::PgPool;
use workload::{WorkloadRepo, WorkloadRepository, WorkloadUsecase, WorkloadView};

/// Run `f` against a freshly-migrated `PgPool`. Each invocation
/// applies the migrations of the four crates the workload reads before
/// the test body runs, so the tests do not assume any pre-existing
/// schema state.
async fn with_pool<F, Fut, T>(f: F) -> T
where
    F: FnOnce(PgPool) -> Fut,
    Fut: std::future::Future<Output = T>,
{
    let _ = dotenvy::dotenv();
    let url = std::env::var("AEGIS_TEST_DATABASE_URL").unwrap_or_else(|_| {
        panic!(
            "AEGIS_TEST_DATABASE_URL must be set (or present in .env at the workspace root) \
             to run --ignored tests"
        )
    });

    let pool = PgPool::connect(&url)
        .await
        .expect("connect to PostgreSQL via AEGIS_TEST_DATABASE_URL");

    // Drop the live tables the workload reads and the `_sqlx_migrations`
    // bookkeeping so the migrations below start from scratch. This is
    // destructive but safe because the integration tests own the
    // schema — the live DB is the test database, not a shared staging
    // environment.
    sqlx::query("DROP TABLE IF EXISTS assignees CASCADE")
        .execute(&pool)
        .await
        .expect("drop assignees");
    sqlx::query("DROP TABLE IF EXISTS missions CASCADE")
        .execute(&pool)
        .await
        .expect("drop missions");
    sqlx::query("DROP TABLE IF EXISTS mission_issues CASCADE")
        .execute(&pool)
        .await
        .expect("drop mission_issues");
    sqlx::query("DROP TABLE IF EXISTS mission_agent_notes CASCADE")
        .execute(&pool)
        .await
        .expect("drop mission_agent_notes");
    sqlx::query("DROP TABLE IF EXISTS crf_forms CASCADE")
        .execute(&pool)
        .await
        .expect("drop crf_forms");
    sqlx::query("DROP TABLE IF EXISTS crf_versions CASCADE")
        .execute(&pool)
        .await
        .expect("drop crf_versions");
    sqlx::query("DROP TABLE IF EXISTS project_members CASCADE")
        .execute(&pool)
        .await
        .expect("drop project_members");
    sqlx::query("DROP TABLE IF EXISTS project_branches CASCADE")
        .execute(&pool)
        .await
        .expect("drop project_branches");
    sqlx::query("DROP TABLE IF EXISTS projects CASCADE")
        .execute(&pool)
        .await
        .expect("drop projects");
    sqlx::query("DROP TABLE IF EXISTS users CASCADE")
        .execute(&pool)
        .await
        .expect("drop users");
    sqlx::query("DROP TABLE IF EXISTS _sqlx_migrations CASCADE")
        .execute(&pool)
        .await
        .expect("drop sqlx_migrations bookkeeping");

    // Four crates' migration sets share the one `_sqlx_migrations`
    // table, so each migrator has to tolerate the versions it does
    // not know about — otherwise the second one fails the version
    // check with `VersionMissing` on the first one's version.
    let mut mission_migrations = sqlx::migrate!("../mission/migrations");
    mission_migrations.set_ignore_missing(true);
    mission_migrations
        .run(&pool)
        .await
        .expect("run mission migrations");

    let mut crf_migrations = sqlx::migrate!("../crf/migrations");
    crf_migrations.set_ignore_missing(true);
    crf_migrations.run(&pool).await.expect("run crf migrations");

    let mut project_migrations = sqlx::migrate!("../project/migrations");
    project_migrations.set_ignore_missing(true);
    project_migrations
        .run(&pool)
        .await
        .expect("run project migrations");

    let mut user_migrations = sqlx::migrate!("../user/migrations");
    user_migrations.set_ignore_missing(true);
    user_migrations
        .run(&pool)
        .await
        .expect("run user migrations");

    f(pool).await
}

/// Build a value unique to this run, for the columns under a unique
/// constraint.
fn unique(prefix: &str) -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{prefix}-{nanos:x}-{count}")
}

/// Seed a person. Returns the person's code.
async fn seed_user(pool: &PgPool, code: &str, active: bool) -> String {
    sqlx::query("INSERT INTO users (code, name, role, active) VALUES ($1, $2, 'general', $3)")
        .bind(code)
        .bind(format!("Name of {code}"))
        .bind(active)
        .execute(pool)
        .await
        .expect("insert users row");
    code.to_string()
}

/// Seed a project. Returns the project's id.
async fn seed_project(pool: &PgPool, code: &str, active: bool) -> i32 {
    let id: i32 = sqlx::query_scalar(
        "INSERT INTO projects (code, description, active) VALUES ($1, '', $2) RETURNING id",
    )
    .bind(code)
    .bind(active)
    .fetch_one(pool)
    .await
    .expect("insert projects row");
    id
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
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO crf_versions (project_code, name, active) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(project_code)
    .bind(name)
    .bind(active)
    .fetch_one(pool)
    .await
    .expect("insert crf_versions row");
    id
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
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO missions (project_code, mission_kind, mission_code) \
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(project_code)
    .bind(kind)
    .bind(code)
    .fetch_one(pool)
    .await
    .expect("insert missions row");
    id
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

/// The whole fixture set, shared by the tests below.
///
/// * `alice` is the dev **and** the QC of one pending CRF mission, and
///   the leader of one active project (in both of its teams).
/// * `bob` has one pending CRF mission and leads one active project.
/// * `carol` has been deactivated.
/// * `dave` is active and carries nothing.
/// * `erin` is active, leads one active project, and has no pending
///   form.
async fn seed_all(pool: &PgPool) {
    let tag = unique("wl");

    let alice = seed_user(pool, &format!("alice-{tag}"), true).await;
    let bob = seed_user(pool, &format!("bob-{tag}"), true).await;
    let _carol = seed_user(pool, &format!("carol-{tag}"), false).await;
    let _dave = seed_user(pool, &format!("dave-{tag}"), true).await;
    let erin = seed_user(pool, &format!("erin-{tag}"), true).await;

    let project_one = seed_project(pool, &format!("P1-{tag}"), true).await;
    let project_two = seed_project(pool, &format!("P2-{tag}"), true).await;
    let _deleted_project = seed_project(pool, &format!("P3-{tag}"), false).await;
    // A project whose CRF design has no version in force: nothing
    // about it is outstanding work.
    let _no_active_project = seed_project(pool, &format!("P4-{tag}"), true).await;

    // Alice leads project one in both of its teams: one project, one
    // unit. Bob leads project two. Erin leads project two too.
    seed_team_member(pool, project_one, "members", "leader", &alice).await;
    seed_team_member(pool, project_one, "unblind_members", "leader", &alice).await;
    seed_team_member(pool, project_one, "members", "worker", &bob).await;
    seed_team_member(pool, project_two, "members", "leader", &bob).await;
    seed_team_member(pool, project_two, "members", "leader", &erin).await;

    // Project one has an active version and a draft one. Project two
    // has an active version of its own. Project four has a draft
    // version only.
    let active_one = seed_crf_version(pool, &format!("P1-{tag}"), "active", true).await;
    let draft_one = seed_crf_version(pool, &format!("P1-{tag}"), "draft", false).await;
    let active_two = seed_crf_version(pool, &format!("P2-{tag}"), "active", true).await;
    let _draft_four = seed_crf_version(pool, &format!("P4-{tag}"), "draft", false).await;

    // The pending form of the active version, an approved form, and a
    // pending form that lives only in the draft version.
    seed_crf_form(pool, active_one, "F01", false).await;
    seed_crf_form(pool, active_one, "F02", true).await;
    seed_crf_form(pool, draft_one, "F03", false).await;
    seed_crf_form(pool, active_two, "F04", false).await;

    // Alice is the dev and the QC of the pending mission: one form,
    // one unit.
    let pending = seed_mission(pool, &format!("P1-{tag}"), "crf", "F01").await;
    seed_assignee(pool, pending, &alice, "dev").await;
    seed_assignee(pool, pending, &alice, "qc").await;

    // Alice is also on a mission whose form is approved, and on one
    // whose form is only in the draft version: neither is outstanding
    // work.
    let approved = seed_mission(pool, &format!("P1-{tag}"), "crf", "F02").await;
    seed_assignee(pool, approved, &alice, "dev").await;
    let draft = seed_mission(pool, &format!("P1-{tag}"), "crf", "F03").await;
    seed_assignee(pool, draft, &alice, "dev").await;

    // A mission of another kind is not a CRF mission.
    let other_kind = seed_mission(pool, &format!("P1-{tag}"), "sdtm_spec", "F05").await;
    seed_assignee(pool, other_kind, &alice, "dev").await;

    // A mission in a project that has been soft-deleted is not
    // outstanding work either.
    let deleted = seed_mission(pool, &format!("P3-{tag}"), "crf", "F06").await;
    seed_assignee(pool, deleted, &alice, "dev").await;

    // A mission in a project with no active CRF version is not
    // outstanding work either: the form it stands for is not the one
    // in force.
    let no_active = seed_mission(pool, &format!("P4-{tag}"), "crf", "F07").await;
    seed_assignee(pool, no_active, &alice, "dev").await;

    // Bob's one pending mission.
    let bob_pending = seed_mission(pool, &format!("P2-{tag}"), "crf", "F04").await;
    seed_assignee(pool, bob_pending, &bob, "dev").await;
}

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn the_workload_counts_the_pending_forms_of_the_active_version() {
    with_pool(|pool| async move {
        seed_all(&pool).await;
        let repo = WorkloadRepo::new(pool);

        let workloads = repo.list().await.expect("workload");

        // Alice: one pending form (her mission's dev and QC rows are
        // one form), and nothing else — the approved form, the draft
        // version's form, the project with no active version, the other
        // mission kind, and the deleted project are all out.
        let alice = workloads
            .iter()
            .find(|w| w.user_code.starts_with("alice-"))
            .expect("alice has a workload");
        assert_eq!(alice.mission_workload, 1, "one pending form is one unit");
        assert_eq!(alice.leader_workload, 1);

        // Bob: one pending form, and one project led.
        let bob = workloads
            .iter()
            .find(|w| w.user_code.starts_with("bob-"))
            .expect("bob has a workload");
        assert_eq!(bob.mission_workload, 1);
        assert_eq!(bob.leader_workload, 1);

        // Erin leads a project and waits on nothing: she is in the
        // answer with a zero mission workload.
        let erin = workloads
            .iter()
            .find(|w| w.user_code.starts_with("erin-"))
            .expect("erin has a workload");
        assert_eq!(erin.mission_workload, 0);
        assert_eq!(erin.leader_workload, 1);

        // Carol is deactivated and Dave carries nothing: neither is in
        // the answer.
        assert!(!workloads.iter().any(|w| w.user_code.starts_with("carol-")));
        assert!(!workloads.iter().any(|w| w.user_code.starts_with("dave-")));
    })
    .await;
}

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn the_answer_carries_one_row_for_everyone_carrying_something() {
    with_pool(|pool| async move {
        seed_all(&pool).await;
        let usecase = WorkloadUsecase::new(WorkloadRepo::new(pool));

        let views: Vec<WorkloadView> = usecase.list().await.expect("list");

        // Alice, Bob and Erin carry something; Carol is deactivated and
        // Dave carries nothing.
        assert_eq!(views.len(), 3);

        // The rows come back in the order the query asks for: by the
        // person's code.
        let codes: Vec<&str> = views.iter().map(|v| v.user_code.as_str()).collect();
        let mut sorted = codes.clone();
        sorted.sort_unstable();
        assert_eq!(codes, sorted, "the rows are ordered by the user's code");
    })
    .await;
}

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn a_project_has_at_most_one_active_crf_version() {
    with_pool(|pool| async move {
        let tag = unique("wl");
        let project_code = format!("PA-{tag}");
        seed_project(&pool, &project_code, true).await;
        let first = seed_crf_version(&pool, &project_code, "first", true).await;
        let second = seed_crf_version(&pool, &project_code, "second", false).await;

        // The database's own rule: a partial unique index over the
        // project's active rows refuses a second active version.
        let err = sqlx::query("UPDATE crf_versions SET active = TRUE WHERE id = $1")
            .bind(second)
            .execute(&pool)
            .await
            .expect_err("a second active version is refused");
        assert_eq!(
            err.as_database_error()
                .and_then(|e| e.constraint())
                .unwrap_or_default(),
            "crf_versions_one_active_per_project",
        );

        // The version that was in force is still the one in force.
        let active: bool = sqlx::query_scalar("SELECT active FROM crf_versions WHERE id = $1")
            .bind(first)
            .fetch_one(&pool)
            .await
            .expect("read the version back");
        assert!(active);
    })
    .await;
}
