// Row -> domain conversion for the SQLx repository.
//
// `WorkloadCountRow` is the shape returned by `sqlx::query_as`
// (derived via the `FromRow` derive macro from the `sqlx` crate). The
// mapping from a row to a domain `WorkloadCount` is a single
// `TryFrom` impl: the row's columns are already the domain's
// columns, so the conversion cannot fail.
//
// The module is `pub(crate)` (see `persistence/postgres.rs`) and
// `WorkloadCountRow` is NOT re-exported at the crate root: it is an
// internal bridge between SQLx's `FromRow` derive and the domain
// `WorkloadCount` type, and the only caller is the repository itself.

use std::convert::TryFrom;

use sqlx::FromRow;

use crate::domain::{DomainError, WorkloadCount};

#[derive(Clone, FromRow)]
pub struct WorkloadCountRow {
    pub user_code: String,
    pub user_name: String,
    pub workload_count: i64,
}

impl TryFrom<WorkloadCountRow> for WorkloadCount {
    type Error = DomainError;

    fn try_from(row: WorkloadCountRow) -> Result<Self, Self::Error> {
        Ok(WorkloadCount::new(
            row.user_code,
            row.user_name,
            row.workload_count,
        ))
    }
}
