//! `WorkloadService` adapter over the `WorkloadRepository` port.
//!
//! Hosts `WorkloadServiceImpl<R>` — the implementation of
//! `apis::workload::WorkloadService` that adapts
//! `workload::WorkloadUsecase` to the API contract. Behaviour is
//! exercised by `tests`, which wires the adapter on top of an
//! in-memory `WorkloadRepository` so no live PostgreSQL connection is
//! required.

use async_trait::async_trait;

use apis::workload::{WorkloadApiError, WorkloadService, WorkloadView};

use crate::domain::WorkloadRepository;
use crate::usecase::{UsecaseError, WorkloadUsecase};

/// Adapter that implements [`WorkloadService`] on top of a
/// [`WorkloadUsecase`].
///
/// Generic over the persistence port (`R: WorkloadRepository`) so the
/// adapter can be exercised against in-memory fakes in tests and
/// against the PostgreSQL-backed [`WorkloadRepo`](crate::WorkloadRepo)
/// in production.
pub struct WorkloadServiceImpl<R: WorkloadRepository> {
    usecase: WorkloadUsecase<R>,
}

impl<R: WorkloadRepository> WorkloadServiceImpl<R> {
    /// Build a new `WorkloadServiceImpl` wrapping the supplied usecase.
    pub fn new(usecase: WorkloadUsecase<R>) -> Self {
        Self { usecase }
    }
}

/// Project the usecase-layer `WorkloadView` into the API-layer
/// `WorkloadView`. Field-for-field because the two structs are kept
/// identical by design.
fn workload_view_from_internal(view: crate::usecase::WorkloadView) -> WorkloadView {
    WorkloadView {
        user_code: view.user_code,
        user_name: view.user_name,
        mission_workload: view.mission_workload,
        leader_workload: view.leader_workload,
    }
}

/// Translate a [`UsecaseError`] into the API's [`WorkloadApiError`].
impl From<UsecaseError> for WorkloadApiError {
    fn from(err: UsecaseError) -> Self {
        match err {
            UsecaseError::Validation(domain) => WorkloadApiError::Validation(domain.to_string()),
            UsecaseError::Repository(domain) => WorkloadApiError::Repository(domain.to_string()),
        }
    }
}

#[async_trait]
impl<R: WorkloadRepository> WorkloadService for WorkloadServiceImpl<R> {
    async fn list(&self) -> Result<Vec<WorkloadView>, WorkloadApiError> {
        let views = self.usecase.list().await?;
        Ok(views.into_iter().map(workload_view_from_internal).collect())
    }
}
