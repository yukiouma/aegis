// PostgreSQL-backed implementation of `WorkloadRepository`.
//
// This module intentionally uses SQLx's *runtime* query API
// (`sqlx::query_as`) rather than the `query_as!` / `query!`
// compile-time-checked macros. The compile-time macros require either
// a live `DATABASE_URL` or a checked-in `sqlx-data.json` offline
// metadata cache, neither of which the workspace build currently
// provides.
//
// The query below reads four crates' schemas between them. The links
// it follows are the ones the rest of the application follows:
//
//  * a **mission** and a **CRF form** are the same piece of work when
//    the mission's code is the form's code inside one project — there
//    is no foreign key between them, and this join is by that naming
//    convention;
//  * the form that counts is the one in the project's **active CRF
//    version**, which the database holds as a flag on the version;
//  * a **mission**'s project is named by its code, and the project's
//    team is a table of people with a role, `leader` or `worker`.
//
// The two kinds of workload are counted in two common table
// expressions and joined onto the people, so that one row is one
// person's two counts. A person with no unit of either kind is left
// out of the answer.

use std::convert::TryFrom;

use async_trait::async_trait;
use sqlx::PgPool;

use crate::domain::{DomainError, Workload, WorkloadRepository};

use super::row::WorkloadRow;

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
    WITH mission_workload AS (
        SELECT a.user_code AS user_code,
               COUNT(DISTINCT m.id) AS workload
        FROM missions m
        JOIN assignees a ON a.mission_id = m.id
        JOIN projects p ON p.code = m.project_code AND p.active = TRUE
        JOIN crf_versions v ON v.project_code = m.project_code AND v.active = TRUE
        JOIN crf_forms f ON f.version_id = v.id AND f.code = m.mission_code
        WHERE m.mission_kind = 'crf'
          AND f.approved = FALSE
        GROUP BY a.user_code
    ),
    leader_workload AS (
        SELECT pm.user_code AS user_code,
               COUNT(DISTINCT pm.project_id) AS workload
        FROM project_members pm
        JOIN projects p ON p.id = pm.project_id AND p.active = TRUE
        WHERE pm.role_type = 'leader'
        GROUP BY pm.user_code
    )
    SELECT u.code AS user_code,
           u.name AS user_name,
           COALESCE(mw.workload, 0) AS mission_workload,
           COALESCE(lw.workload, 0) AS leader_workload
    FROM users u
    LEFT JOIN mission_workload mw ON mw.user_code = u.code
    LEFT JOIN leader_workload lw ON lw.user_code = u.code
    WHERE u.active = TRUE
      AND (COALESCE(mw.workload, 0) > 0 OR COALESCE(lw.workload, 0) > 0)
    ORDER BY u.code";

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
    async fn list(&self) -> Result<Vec<Workload>, DomainError> {
        let rows: Vec<WorkloadRow> = sqlx::query_as(MISSION_WORKLOAD_SQL)
            .fetch_all(&self.pool)
            .await
            .map_err(map_db_error)?;
        rows.into_iter().map(Workload::try_from).collect()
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
