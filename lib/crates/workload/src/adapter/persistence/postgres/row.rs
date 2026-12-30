// Row -> domain conversion for the SQLx repository.
//
// `WorkloadRow` is the shape returned by `sqlx::query_as` (derived via
// the `FromRow` derive macro from the `sqlx` crate). The mapping from a
// row to a domain `Workload` is a single `TryFrom` impl: the row's
// columns are already the domain's columns, so the only thing that can
// go wrong is a row that is not a workload — a person with no code, or a
// count that is not a number of units.
//
// The module is `pub(crate)` (see `persistence/postgres.rs`) and
// `WorkloadRow` is NOT re-exported at the crate root: it is an
// internal bridge between SQLx's `FromRow` derive and the domain
// `Workload` type, and the only caller is the repository itself.

use std::convert::TryFrom;

use sqlx::FromRow;

use crate::domain::{DomainError, Workload};

#[derive(Clone, FromRow)]
pub struct WorkloadRow {
    pub user_code: String,
    pub user_name: String,
    pub mission_workload: i64,
    pub leader_workload: i64,
}

impl TryFrom<WorkloadRow> for Workload {
    type Error = DomainError;

    fn try_from(row: WorkloadRow) -> Result<Self, Self::Error> {
        Workload::new(
            row.user_code,
            row.user_name,
            row.mission_workload,
            row.leader_workload,
        )
    }
}
