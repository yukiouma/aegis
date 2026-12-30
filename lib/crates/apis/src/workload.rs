//! Outbound port for the workload of every user in the system.
//!
//! See [`WorkloadService`] for the trait surface. The supporting
//! types (`WorkloadView`, `WorkloadApiError`) are defined alongside
//! the trait so a single `use apis::workload::*;` brings the whole
//! contract into scope.

use async_trait::async_trait;
use thiserror::Error;

/// Error surface returned by every [`WorkloadService`] method.
///
/// Adapters map backend-specific errors (e.g.
/// `workload::UsecaseError`) into this type at the implementation
/// boundary.
#[derive(Debug, Clone, Error)]
pub enum WorkloadApiError {
    #[error("validation failed: {0}")]
    Validation(String),

    #[error("repository error: {0}")]
    Repository(String),
}

/// The workload of one user.
///
/// Two kinds of work are counted for a user: the **mission workload**
/// — the CRF forms they are waiting on — and the **leader workload**
/// — the projects they lead. Both are counts of units, never of
/// hours.
///
/// Only the people carrying something are in the answer: a user whose
/// two counts are both zero is not a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkloadView {
    pub user_code: String,
    pub user_name: String,
    pub mission_workload: i64,
    pub leader_workload: i64,
}

/// Outbound port for the workload of every user in the system.
///
/// `Send + Sync` so a `Box<dyn WorkloadService>` can be shared state
/// in an async server (axum, tarpc, etc.). Object-safe: no generic
/// methods, no `Self` in return position beyond `&self`.
///
/// Implementations adapt a backend's usecase layer (e.g.
/// `workload::WorkloadUsecase`) into this contract.
#[async_trait]
pub trait WorkloadService: Send + Sync {
    /// The workload of every user who is carrying something, ordered by
    /// the user's code.
    async fn list(&self) -> Result<Vec<WorkloadView>, WorkloadApiError>;
}
