//! PostgreSQL-backed implementation of `WorkloadRepository`.
//!
//! This module intentionally uses SQLx's *runtime* query API
//! (`sqlx::query_as`) rather than the `query_as!` / `query!`
//! compile-time-checked macros. The compile-time macros require
//! either a live `DATABASE_URL` or a checked-in `sqlx-data.json`
//! offline metadata cache, neither of which the workspace build
//! currently provides.
//!
//! This crate owns no tables. Its queries read the tables the mission,
//! crf, project and user crates own, which is what makes it a
//! read-model crate; see the crate's README and the decision record
//! that goes with it.
//!
//! `row` is kept `pub(crate)` and is NOT re-exported at the crate
//! root: `WorkloadRow` is an internal row shape that exists only to
//! bridge SQLx's `FromRow` derive into the domain `Workload` type.

pub(crate) mod row;
#[cfg(test)]
mod tests;
mod workload_repo;

pub use workload_repo::WorkloadRepo;
