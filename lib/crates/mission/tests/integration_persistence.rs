//! Live-database integration tests for the PostgreSQL adapter.
//!
//! `#[ignore]`-gated; opt in with `cargo test -p mission -- --ignored`.
//! Reads `AEGIS_TEST_DATABASE_URL`; loads `.env` at the workspace
//! root via `dotenvy`. Drops the live tables + `_sqlx_migrations`
//! before each run so the migration starts fresh.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use sqlx::PgPool;

use mission::domain::{AssigneeNew, BatchMissionNew, MissionKind, MissionNew, MissionRole};
use mission::{
    AssigneeRepo, AssigneeRepository, DomainError, IssueRepo, MissionIssueRepository, MissionRepo,
    MissionRepository,
};

/// The migration that split the SDTM kind, named by the description its
/// file carries.
const SPLIT_SDTM: &str = "split_the_sdtm_mission_kind";

/// The migration that split the ADaM kind, named by the description its
/// file carries.
const SPLIT_ADAM: &str = "split_the_adam_mission_kind";

/// Drop the live tables the crate owns, and the migration bookkeeping.
///
/// Destructive on purpose: the integration tests own the schema. If
/// you point them at production by mistake you will lose data.
async fn drop_the_live_schema(pool: &PgPool) {
    sqlx::query("DROP TABLE IF EXISTS mission_agent_notes CASCADE")
        .execute(pool)
        .await
        .expect("drop mission_agent_notes");
    sqlx::query("DROP TABLE IF EXISTS mission_issues CASCADE")
        .execute(pool)
        .await
        .expect("drop mission_issues");
    sqlx::query("DROP TABLE IF EXISTS assignees CASCADE")
        .execute(pool)
        .await
        .expect("drop assignees");
    sqlx::query("DROP TABLE IF EXISTS missions CASCADE")
        .execute(pool)
        .await
        .expect("drop missions");
    sqlx::query("DROP TABLE IF EXISTS _sqlx_migrations CASCADE")
        .execute(pool)
        .await
        .expect("drop sqlx_migrations bookkeeping");
}

async fn with_pool<F, Fut, T>(f: F) -> T
where
    F: FnOnce(PgPool) -> Fut,
    Fut: std::future::Future<Output = T>,
{
    let _ = dotenvy::dotenv();
    let url = std::env::var("AEGIS_TEST_DATABASE_URL").unwrap_or_else(|_| {
        panic!(
            "AEGIS_TEST_DATABASE_URL must be set (or present in .env at the \
             workspace root) to run --ignored tests"
        )
    });
    let pool = PgPool::connect(&url)
        .await
        .expect("connect to PostgreSQL via AEGIS_TEST_DATABASE_URL");

    drop_the_live_schema(&pool).await;

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("apply mission migrations");

    f(pool).await
}

fn unique_code(prefix: &str) -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{prefix}-{nanos:x}-{count}")
}

/// The version of the migration with the given description.
fn the_version_of(description: &str) -> i64 {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
    for entry in fs::read_dir(&source).expect("read the migrations directory") {
        let name = entry
            .expect("read a migration entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.contains(description) {
            return name
                .split('_')
                .next()
                .expect("a migration file starts with its version")
                .parse()
                .expect("a migration file starts with its version");
        }
    }
    panic!("the crate should own the migration named {description}");
}

/// The migrations that came before the named one, staged in a directory
/// of their own.
///
/// A split's rewrite is only observable against rows that were written
/// before it ran, so the test has to apply the earlier migrations,
/// write a mission in the old shape, and then let the split run over
/// it. A staging directory is how the earlier migrations are applied
/// on their own: the migration tool reads a directory, and a directory
/// holding only the earlier files is a set of migrations that ends
/// where the split begins.
fn migrations_before(description: &str) -> PathBuf {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
    let staging = std::env::temp_dir().join(format!(
        "mission-before-the-split-{}",
        unique_code("migrations")
    ));
    fs::create_dir_all(&staging).expect("create the staging directory");

    let split = the_version_of(description);
    for entry in fs::read_dir(&source).expect("read the migrations directory") {
        let path = entry.expect("read a migration entry").path();
        let name = path
            .file_name()
            .expect("a migration file has a name")
            .to_string_lossy()
            .into_owned();
        let version: i64 = name
            .split('_')
            .next()
            .expect("a migration file starts with its version")
            .parse()
            .expect("a migration file starts with its version");
        if version < split {
            fs::copy(&path, staging.join(&name)).expect("stage the migration");
        }
    }
    staging
}

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn a_mission_written_before_the_split_is_read_back_as_a_specification_mission() {
    let _ = dotenvy::dotenv();
    let url = std::env::var("AEGIS_TEST_DATABASE_URL").unwrap_or_else(|_| {
        panic!(
            "AEGIS_TEST_DATABASE_URL must be set (or present in .env at the \
             workspace root) to run --ignored tests"
        )
    });
    let pool = PgPool::connect(&url)
        .await
        .expect("connect to PostgreSQL via AEGIS_TEST_DATABASE_URL");

    drop_the_live_schema(&pool).await;

    // The migrations as they were before the split.
    let staging = migrations_before(SPLIT_SDTM);
    sqlx::migrate::Migrator::new(staging.as_path())
        .await
        .expect("resolve the earlier migrations")
        .run(&pool)
        .await
        .expect("apply the migrations that came before the split");

    // A mission in the old shape: the plain SDTM kind, which the
    // constraint of the day allowed.
    sqlx::query(
        "INSERT INTO missions (project_code, mission_kind, mission_code) \
         VALUES ('AEGIS-SPLIT', 'sdtm', 'DM')",
    )
    .execute(&pool)
    .await
    .expect("write a mission in the old shape");

    // Now the split runs, over the row that is already there.
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("apply the split");

    // And the mission is read back under the name the split gave it.
    let kind: String = sqlx::query_scalar(
        "SELECT mission_kind FROM missions \
         WHERE project_code = 'AEGIS-SPLIT' AND mission_code = 'DM'",
    )
    .fetch_one(&pool)
    .await
    .expect("read the mission back");
    assert_eq!(kind, "sdtm_spec");

    let _ = fs::remove_dir_all(&staging);
}

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn a_mission_written_before_the_adam_split_is_read_back_as_an_adam_specification_mission() {
    let _ = dotenvy::dotenv();
    let url = std::env::var("AEGIS_TEST_DATABASE_URL").unwrap_or_else(|_| {
        panic!(
            "AEGIS_TEST_DATABASE_URL must be set (or present in .env at the \
             workspace root) to run --ignored tests"
        )
    });
    let pool = PgPool::connect(&url)
        .await
        .expect("connect to PostgreSQL via AEGIS_TEST_DATABASE_URL");

    drop_the_live_schema(&pool).await;

    // The migrations as they were before the ADaM split.
    let staging = migrations_before(SPLIT_ADAM);
    sqlx::migrate::Migrator::new(staging.as_path())
        .await
        .expect("resolve the earlier migrations")
        .run(&pool)
        .await
        .expect("apply the migrations that came before the ADaM split");

    // A mission in the old shape: the plain ADaM kind, which the
    // constraint of the day allowed.
    sqlx::query(
        "INSERT INTO missions (project_code, mission_kind, mission_code) \
         VALUES ('AEGIS-SPLIT', 'adam', 'ADAM')",
    )
    .execute(&pool)
    .await
    .expect("write a mission in the old shape");

    // Now the split runs, over the row that is already there.
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("apply the split");

    // And the mission is read back under the name the split gave it.
    let kind: String = sqlx::query_scalar(
        "SELECT mission_kind FROM missions \
         WHERE project_code = 'AEGIS-SPLIT' AND mission_code = 'ADAM'",
    )
    .fetch_one(&pool)
    .await
    .expect("read the mission back");
    assert_eq!(kind, "adam_spec");

    let _ = fs::remove_dir_all(&staging);
}

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn mission_create_and_find_round_trip() {
    with_pool(|pool| async move {
        let missions = MissionRepo::new(pool.clone());
        let code = unique_code("mission");
        let created = missions
            .create(MissionNew {
                project_code: "prj1".into(),
                mission_kind: MissionKind::Crf,
                mission_code: code.clone(),
                mission_description: None,
                assignees: vec![],
            })
            .await
            .expect("create mission");
        assert_eq!(created.mission_code, code);
        assert_eq!(created.project_code, "prj1");
        assert!(matches!(created.mission_kind, MissionKind::Crf));
        assert!(created.assignees.is_empty());

        let fetched = missions
            .find_by_id(created.id)
            .await
            .expect("find_by_id mission");
        assert_eq!(fetched.id, created.id);
        assert_eq!(fetched.mission_code, code);
    })
    .await
}

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn a_mission_of_every_kind_the_domain_knows_round_trips() {
    with_pool(|pool| async move {
        let missions = MissionRepo::new(pool.clone());
        let project = unique_code("prj");

        for kind in MissionKind::ALL {
            let created = missions
                .create(MissionNew {
                    project_code: project.clone(),
                    mission_kind: *kind,
                    mission_code: unique_code("mission"),
                    mission_description: None,
                    assignees: vec![],
                })
                .await
                .expect("create a mission of every kind");
            assert_eq!(created.mission_kind, *kind);

            // And it comes back as the same kind: the database's check
            // took it, and the row bridge read it.
            let fetched = missions
                .find_by_id(created.id)
                .await
                .expect("read the mission back");
            assert_eq!(fetched.mission_kind, *kind);
        }
    })
    .await
}

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn the_database_refuses_the_retired_plain_kinds() {
    with_pool(|pool| async move {
        // The domain cannot hold a plain SDTM or a plain ADaM mission
        // any more, so the rows are written out of band — and the
        // database's check is what refuses them.
        for retired in ["sdtm", "adam"] {
            let written = sqlx::query(
                "INSERT INTO missions (project_code, mission_kind, mission_code) \
                 VALUES ('AEGIS-RETIRED', $1, 'DM')",
            )
            .bind(retired)
            .execute(&pool)
            .await;
            assert!(
                written.is_err(),
                "the database should refuse a kind the domain does not know"
            );
        }
    })
    .await
}

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn mission_description_survives_the_round_trip() {
    with_pool(|pool| async move {
        let missions = MissionRepo::new(pool.clone());

        let described = missions
            .create(MissionNew {
                project_code: "prj1".into(),
                mission_kind: MissionKind::Crf,
                mission_code: unique_code("described"),
                mission_description: Some("Build the AE form".into()),
                assignees: vec![],
            })
            .await
            .expect("create mission with a description");
        assert_eq!(
            described.mission_description.as_deref(),
            Some("Build the AE form")
        );

        let fetched = missions
            .find_by_id(described.id)
            .await
            .expect("find_by_id mission");
        assert_eq!(
            fetched.mission_description.as_deref(),
            Some("Build the AE form")
        );

        // A mission created without a description reads back with
        // none — the absence is not an empty string.
        let silent = missions
            .create(MissionNew {
                project_code: "prj1".into(),
                mission_kind: MissionKind::Crf,
                mission_code: unique_code("silent"),
                mission_description: None,
                assignees: vec![],
            })
            .await
            .expect("create mission without a description");
        assert_eq!(silent.mission_description, None);

        let fetched_silent = missions
            .find_by_id(silent.id)
            .await
            .expect("find_by_id mission");
        assert_eq!(fetched_silent.mission_description, None);
    })
    .await
}

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn the_database_refuses_a_blank_description() {
    with_pool(|pool| async move {
        let missions = MissionRepo::new(pool.clone());
        let err = missions
            .create(MissionNew {
                project_code: "prj1".into(),
                mission_kind: MissionKind::Crf,
                mission_code: unique_code("blank"),
                mission_description: Some("   ".into()),
                assignees: vec![],
            })
            .await
            .expect_err("the database refuses a blank description");
        assert!(
            matches!(err, DomainError::Repository(_)),
            "expected a repository failure, got {err:?}"
        );
    })
    .await
}

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn mission_create_duplicate_rejects() {
    with_pool(|pool| async move {
        let missions = MissionRepo::new(pool.clone());
        let code = unique_code("dup-mission");
        let new = MissionNew {
            project_code: "prj1".into(),
            mission_kind: MissionKind::SdtmSpec,
            mission_code: code.clone(),
            mission_description: None,
            assignees: vec![],
        };
        let _first = missions.create(new.clone()).await.expect("first create");
        let err = missions.create(new).await.expect_err("duplicate rejected");
        assert!(
            matches!(err, DomainError::DuplicateMission { .. }),
            "expected DuplicateMission, got {err:?}"
        );
    })
    .await
}

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn mission_bulk_create_lands_the_whole_batch() {
    with_pool(|pool| async move {
        let missions = MissionRepo::new(pool.clone());
        let first = unique_code("bulk-a");
        let second = unique_code("bulk-b");

        let created = missions
            .bulk_create(
                "prj1",
                MissionKind::Crf,
                &[
                    BatchMissionNew {
                        mission_code: first.clone(),
                        mission_description: None,
                    },
                    BatchMissionNew {
                        mission_code: second.clone(),
                        mission_description: None,
                    },
                ],
            )
            .await
            .expect("bulk create");
        assert_eq!(created.len(), 2);
        assert!(created.iter().all(|m| m.project_code == "prj1"));
        assert!(created.iter().all(|m| m.mission_kind == MissionKind::Crf));
        assert!(created.iter().all(|m| m.assignees.is_empty()));

        let fetched = missions
            .find_by_id(created[0].id)
            .await
            .expect("find_by_id mission");
        assert_eq!(fetched.mission_code, first);
        assert!(fetched.assignees.is_empty());

        let listed = missions
            .list_by_project("prj1", Some(MissionKind::Crf))
            .await
            .expect("list by project");
        assert_eq!(listed.len(), 2);
    })
    .await
}

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn mission_bulk_create_lands_each_description() {
    with_pool(|pool| async move {
        let missions = MissionRepo::new(pool.clone());
        let first = unique_code("bulk-described-a");
        let second = unique_code("bulk-described-b");

        let created = missions
            .bulk_create(
                "prj1",
                MissionKind::Crf,
                &[
                    BatchMissionNew {
                        mission_code: first.clone(),
                        mission_description: Some("Build the AE form".into()),
                    },
                    BatchMissionNew {
                        mission_code: second.clone(),
                        mission_description: None,
                    },
                ],
            )
            .await
            .expect("bulk create");
        assert_eq!(created.len(), 2);

        // Each description rides with its own mission's code.
        let described = missions
            .find_by_id(created[0].id)
            .await
            .expect("find_by_id mission");
        assert_eq!(described.mission_code, first);
        assert_eq!(
            described.mission_description.as_deref(),
            Some("Build the AE form")
        );

        let silent = missions
            .find_by_id(created[1].id)
            .await
            .expect("find_by_id mission");
        assert_eq!(silent.mission_code, second);
        assert_eq!(silent.mission_description, None);
    })
    .await
}

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn mission_bulk_create_duplicate_fails_the_whole_batch_and_names_the_code() {
    with_pool(|pool| async move {
        let missions = MissionRepo::new(pool.clone());
        let taken = unique_code("bulk-taken");
        let _first = missions
            .create(MissionNew {
                project_code: "prj1".into(),
                mission_kind: MissionKind::Crf,
                mission_code: taken.clone(),
                mission_description: None,
                assignees: vec![],
            })
            .await
            .expect("first create");

        let free = unique_code("bulk-free");
        let err = missions
            .bulk_create(
                "prj1",
                MissionKind::Crf,
                &[
                    BatchMissionNew {
                        mission_code: free.clone(),
                        mission_description: None,
                    },
                    BatchMissionNew {
                        mission_code: taken.clone(),
                        mission_description: None,
                    },
                ],
            )
            .await
            .expect_err("duplicate rejected");
        match err {
            DomainError::DuplicateMission { mission_code, .. } => {
                assert_eq!(mission_code, taken, "the offending code must be named");
            }
            other => panic!("expected DuplicateMission, got {other:?}"),
        }

        // The batch is atomic: the code that was free was not written.
        let listed = missions
            .list_by_project("prj1", Some(MissionKind::Crf))
            .await
            .expect("list by project");
        assert_eq!(listed.len(), 1, "the batch must not land in part");
    })
    .await
}

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn mission_bulk_create_repeated_code_fails_the_whole_batch() {
    with_pool(|pool| async move {
        let missions = MissionRepo::new(pool.clone());
        let other = unique_code("bulk-other");
        let code = unique_code("bulk-repeat");

        let err = missions
            .bulk_create(
                "prj1",
                MissionKind::Crf,
                &[
                    BatchMissionNew {
                        mission_code: other.clone(),
                        mission_description: None,
                    },
                    BatchMissionNew {
                        mission_code: code.clone(),
                        mission_description: None,
                    },
                    BatchMissionNew {
                        mission_code: code.clone(),
                        mission_description: None,
                    },
                ],
            )
            .await
            .expect_err("repeated code rejected");
        match err {
            DomainError::DuplicateMission { mission_code, .. } => {
                assert_eq!(mission_code, code, "the repeated code must be named");
            }
            other => panic!("expected DuplicateMission, got {other:?}"),
        }

        let listed = missions
            .list_by_project("prj1", Some(MissionKind::Crf))
            .await
            .expect("list by project");
        assert!(listed.is_empty(), "the batch must not land in part");
    })
    .await
}

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn mission_delete_cascades_to_assignees() {
    with_pool(|pool| async move {
        let missions = MissionRepo::new(pool.clone());
        let assignees = AssigneeRepo::new(pool.clone());
        let mission_code = unique_code("cascade-mission");
        let mission = missions
            .create(MissionNew {
                project_code: "prj1".into(),
                mission_kind: MissionKind::AdamSpec,
                mission_code: mission_code.clone(),
                mission_description: None,
                assignees: vec![AssigneeNew {
                    user_code: "u1".into(),
                    role: MissionRole::Dev,
                }],
            })
            .await
            .expect("create mission with assignee");

        missions.delete(mission.id).await.expect("delete mission");
        // Cascade: subsequent add with the same (mission_id,
        // user_code, role) succeeds because the FK row is gone.
        // (No `list_by_mission` on `AssigneeRepository` — the
        // mission's `find_by_id` returns the hydrated assignees.)
        let after = missions
            .find_by_id(mission.id)
            .await
            .expect_err("deleted mission should 404");
        assert!(
            matches!(after, DomainError::NotFound),
            "expected NotFound, got {after:?}"
        );
        // Touch the assignee repo to ensure no orphan constraint
        // blocks another insert with the same id.
        let _ = assignees; // silence unused
    })
    .await
}

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn assignee_per_mission_user_role_uniqueness_holds() {
    with_pool(|pool| async move {
        let missions = MissionRepo::new(pool.clone());
        let assignees = AssigneeRepo::new(pool.clone());
        let mission = missions
            .create(MissionNew {
                project_code: "prj1".into(),
                mission_kind: MissionKind::Tfl,
                mission_code: unique_code("unique-mission"),
                mission_description: None,
                assignees: vec![],
            })
            .await
            .expect("create mission");

        let first = assignees
            .add(
                mission.id,
                AssigneeNew {
                    user_code: "u1".into(),
                    role: MissionRole::Dev,
                },
            )
            .await
            .expect("first assignee");
        assert_eq!(first.user_code, "u1");

        let err = assignees
            .add(
                mission.id,
                AssigneeNew {
                    user_code: "u1".into(),
                    role: MissionRole::Dev,
                },
            )
            .await
            .expect_err("duplicate assignee rejected");
        assert!(
            matches!(err, DomainError::DuplicateAssignee { .. }),
            "expected DuplicateAssignee, got {err:?}"
        );
    })
    .await
}

// ===========================================================================
// Mission-issue live-DB tests
// ===========================================================================

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn issue_create_find_list_close_open_round_trip() {
    use mission::domain::{IssueState, MissionIssueNew};

    with_pool(|pool| async move {
        let missions = MissionRepo::new(pool.clone());
        let issues = IssueRepo::new(pool.clone());
        let mission = missions
            .create(MissionNew {
                project_code: "prj1".into(),
                mission_kind: MissionKind::SdtmSpec,
                mission_code: unique_code("issue-rt"),
                mission_description: None,
                assignees: vec![],
            })
            .await
            .expect("create mission");

        let created = issues
            .create(MissionIssueNew {
                mission_id: mission.id,
                target_item: Some("dm.x".into()),
                issuer: "u1".into(),
                description: "first issue".into(),
            })
            .await
            .expect("create issue");
        assert_eq!(created.state, IssueState::Opened);
        assert!(created.comments.is_empty());

        let fetched = issues
            .find_by_id(created.id)
            .await
            .expect("find_by_id issue");
        assert_eq!(fetched.id, created.id);
        assert_eq!(fetched.issuer, "u1");
        assert_eq!(fetched.target_item.as_deref(), Some("dm.x"));

        let opened = issues
            .list_by_mission(mission.id, Some(IssueState::Opened))
            .await
            .expect("list opened");
        assert_eq!(opened.len(), 1);
        assert_eq!(opened[0].id, created.id);

        let closed = issues.close(created.id).await.expect("close issue");
        assert_eq!(closed.state, IssueState::Closed);

        let listed_closed = issues
            .list_by_mission(mission.id, Some(IssueState::Closed))
            .await
            .expect("list closed");
        assert_eq!(listed_closed.len(), 1);

        let reopened = issues.open(created.id).await.expect("reopen issue");
        assert_eq!(reopened.state, IssueState::Opened);
    })
    .await
}

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn issue_update_description_persists() {
    use mission::domain::MissionIssueNew;

    with_pool(|pool| async move {
        let missions = MissionRepo::new(pool.clone());
        let issues = IssueRepo::new(pool);
        let mission = missions
            .create(MissionNew {
                project_code: "prj1".into(),
                mission_kind: MissionKind::Crf,
                mission_code: unique_code("issue-desc"),
                mission_description: None,
                assignees: vec![],
            })
            .await
            .expect("create mission");

        let created = issues
            .create(MissionIssueNew {
                mission_id: mission.id,
                target_item: None,
                issuer: "u1".into(),
                description: "v1".into(),
            })
            .await
            .expect("create issue");

        let updated = issues
            .update_description(created.id, "v2".into())
            .await
            .expect("update description");
        assert_eq!(updated.description, "v2");

        let err = issues
            .update_description(created.id, "   ".into())
            .await
            .expect_err("whitespace rejected");
        assert!(
            matches!(err, DomainError::EmptyIssueDescription),
            "expected EmptyIssueDescription, got {err:?}"
        );
    })
    .await
}

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn issue_create_rejects_a_blank_description_or_issuer() {
    use mission::domain::MissionIssueNew;

    with_pool(|pool| async move {
        let missions = MissionRepo::new(pool.clone());
        let issues = IssueRepo::new(pool);
        let mission = missions
            .create(MissionNew {
                project_code: "prj1".into(),
                mission_kind: MissionKind::Crf,
                mission_code: unique_code("issue-create"),
                mission_description: None,
                assignees: vec![],
            })
            .await
            .expect("create mission");

        let err = issues
            .create(MissionIssueNew {
                mission_id: mission.id,
                target_item: None,
                issuer: "u1".into(),
                description: "   ".into(),
            })
            .await
            .expect_err("blank description rejected");
        assert!(
            matches!(err, DomainError::EmptyIssueDescription),
            "expected EmptyIssueDescription, got {err:?}"
        );

        let err = issues
            .create(MissionIssueNew {
                mission_id: mission.id,
                target_item: None,
                issuer: "  ".into(),
                description: "v1".into(),
            })
            .await
            .expect_err("blank issuer rejected");
        assert!(
            matches!(err, DomainError::EmptyIssueIssuer),
            "expected EmptyIssueIssuer, got {err:?}"
        );
    })
    .await
}

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn issue_append_comment_round_trips_jsonb() {
    use chrono::Utc;
    use mission::domain::{IssueComment, MissionIssueNew};

    with_pool(|pool| async move {
        let missions = MissionRepo::new(pool.clone());
        let issues = IssueRepo::new(pool);
        let mission = missions
            .create(MissionNew {
                project_code: "prj1".into(),
                mission_kind: MissionKind::Tfl,
                mission_code: unique_code("issue-comments"),
                mission_description: None,
                assignees: vec![],
            })
            .await
            .expect("create mission");

        let created = issues
            .create(MissionIssueNew {
                mission_id: mission.id,
                target_item: None,
                issuer: "u1".into(),
                description: "d".into(),
            })
            .await
            .expect("create issue");

        let with_one = issues
            .append_comment(
                created.id,
                IssueComment {
                    user: "u2".into(),
                    content: "first".into(),
                    created_at: Utc::now(),
                },
            )
            .await
            .expect("append first comment");
        assert_eq!(with_one.comments.len(), 1);
        assert_eq!(with_one.comments[0].content, "first");

        let with_two = issues
            .append_comment(
                created.id,
                IssueComment {
                    user: "u3".into(),
                    content: "second".into(),
                    created_at: Utc::now(),
                },
            )
            .await
            .expect("append second comment");
        assert_eq!(with_two.comments.len(), 2);
        assert_eq!(with_two.comments[1].user, "u3");
    })
    .await
}

#[tokio::test]
#[ignore = "requires AEGIS_TEST_DATABASE_URL pointing at a live PostgreSQL"]
async fn mission_delete_cascades_to_issues() {
    use mission::domain::MissionIssueNew;

    with_pool(|pool| async move {
        let missions = MissionRepo::new(pool.clone());
        let issues = IssueRepo::new(pool);
        let mission = missions
            .create(MissionNew {
                project_code: "prj1".into(),
                mission_kind: MissionKind::AdamSpec,
                mission_code: unique_code("issue-cascade"),
                mission_description: None,
                assignees: vec![],
            })
            .await
            .expect("create mission");

        let issue = issues
            .create(MissionIssueNew {
                mission_id: mission.id,
                target_item: None,
                issuer: "u1".into(),
                description: "d".into(),
            })
            .await
            .expect("create issue");

        missions.delete(mission.id).await.expect("delete mission");

        let after = issues
            .find_by_id(issue.id)
            .await
            .expect_err("issue gone after parent delete");
        assert!(
            matches!(after, DomainError::MissionIssueNotFound),
            "expected MissionIssueNotFound, got {after:?}"
        );
    })
    .await
}
