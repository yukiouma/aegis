// PostgreSQL-backed implementation of `WorkloadRepository`.
//
// This module intentionally uses SQLx's *runtime* query API
// (`sqlx::query_as`) rather than the `query_as!` / `query!`
// compile-time-checked macros. The compile-time macros require either
// a live `DATABASE_URL` or a checked-in `sqlx-data.json` offline
// metadata cache, neither of which the workspace build currently
// provides.
//
// The two queries below read four crates' schemas between them. The
// links they follow are the ones the rest of the application follows:
//
//  * a **mission** and a **CRF form** are the same piece of work when
//    the mission's code is the form's code inside one project — there
//    is no foreign key between them, and this join is by that naming
//    convention;
//  * the form that counts is the one in the project's **active CRF
//    version**, which the database holds as a flag on the version;
//  * a **mission**'s project is named by its code, and the project's
//    team is a table of people with a role, `leader` or `worker`.

use std::convert::TryFrom;

use async_trait::async_trait;
use sqlx::PgPool;

use crate::domain::{DomainError, WorkloadCount, WorkloadRepository};

use super::row::WorkloadCountRow;

/// The mission workload of every person who has one.
///
/// A unit is one pending **CRF form**: a form of the project's active
/// **CRF version** whose **approval** is false, named by the code of a
/// CRF **mission** the person is assigned to.
///
/// `COUNT(DISTINCT m.id)` rather than `COUNT(*)`: a person may be
/// both the dev and the QC of one mission, and the two rows in the
/// assignee table are one piece of work, so the mission is counted
/// once.
const MISSION_WORKLOAD_SQL: &str = "
    SELECT a.user_code AS user_code,
           u.name AS user_name,
           COUNT(DISTINCT m.id) AS workload_count
    FROM missions m
    JOIN assignees a ON a.mission_id = m.id
    JOIN users u ON u.code = a.user_code AND u.active = TRUE
    JOIN projects p ON p.code = m.project_code AND p.active = TRUE
    JOIN crf_versions v ON v.project_code = m.project_code AND v.active = TRUE
    JOIN crf_forms f ON f.version_id = v.id AND f.code = m.mission_code
    WHERE m.mission_kind = 'crf'
      AND f.approved = FALSE
    GROUP BY a.user_code, u.name
    ORDER BY a.user_code";

/// The leader workload of every person who has one.
///
/// A unit is one project whose **project team** the person leads. Both
/// teams count — the project team and the unblinded team — because a
/// leader of either may change the project's content.
///
/// `COUNT(DISTINCT pm.project_id)` rather than `COUNT(*)`: a person
/// who leads both teams of one project leads one project.
const LEADER_WORKLOAD_SQL: &str = "
    SELECT pm.user_code AS user_code,
           u.name AS user_name,
           COUNT(DISTINCT pm.project_id) AS workload_count
    FROM project_members pm
    JOIN projects p ON p.id = pm.project_id AND p.active = TRUE
    JOIN users u ON u.code = pm.user_code AND u.active = TRUE
    WHERE pm.role_type = 'leader'
    GROUP BY pm.user_code, u.name
    ORDER BY pm.user_code";

pub struct WorkloadRepo {
    pool: PgPool,
}

impl WorkloadRepo {
    /// Build a new `WorkloadRepo` backed by the supplied `sqlx::PgPool`.
    ///
    /// The repository does not open any connections itself; it stores
    /// the pool and acquires connections lazily on each operation.
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl WorkloadRepository for WorkloadRepo {
    async fn mission_workload(&self) -> Result<Vec<WorkloadCount>, DomainError> {
        let rows: Vec<WorkloadCountRow> = sqlx::query_as(MISSION_WORKLOAD_SQL)
            .fetch_all(&self.pool)
            .await
            .map_err(map_db_error)?;
        rows.into_iter().map(WorkloadCount::try_from).collect()
    }

    async fn leader_workload(&self) -> Result<Vec<WorkloadCount>, DomainError> {
        let rows: Vec<WorkloadCountRow> = sqlx::query_as(LEADER_WORKLOAD_SQL)
            .fetch_all(&self.pool)
            .await
            .map_err(map_db_error)?;
        rows.into_iter().map(WorkloadCount::try_from).collect()
    }
}

/// Map any `sqlx::Error` from a repository query into a `DomainError`.
fn map_db_error(err: sqlx::Error) -> DomainError {
    match err {
        sqlx::Error::RowNotFound => DomainError::Repository("row not found".to_string()),
        sqlx::Error::Database(db_err) => DomainError::Repository(db_err.message().to_string()),
        other => DomainError::Repository(other.to_string()),
    }
}
