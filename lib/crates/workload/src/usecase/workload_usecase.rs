use crate::domain::{Workload, WorkloadRepository};

use super::error::UsecaseError;

/// Safe projection of the workload of one user, returned by the
/// usecase layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkloadView {
    pub user_code: String,
    pub user_name: String,
    pub mission_workload: i64,
    pub leader_workload: i64,
}

impl From<Workload> for WorkloadView {
    fn from(workload: Workload) -> Self {
        Self {
            user_code: workload.user_code,
            user_name: workload.user_name,
            mission_workload: workload.mission_workload,
            leader_workload: workload.leader_workload,
        }
    }
}

/// Async orchestration for reading the workload of every user.
///
/// The usecase projects every `Workload` it returns into a
/// [`WorkloadView`] so the persistence boundary stays consistent, and
/// leaves out the people who are carrying nothing in either kind: the
/// page is about people who are carrying something, and the filtering
/// happens here rather than in the reader.
pub struct WorkloadUsecase<R: WorkloadRepository> {
    repository: R,
}

impl<R: WorkloadRepository> WorkloadUsecase<R> {
    /// Build a new `WorkloadUsecase` wrapping the supplied
    /// `repository`.
    ///
    /// `repository` is the persistence port; pass
    /// [`WorkloadRepo`](crate::WorkloadRepo) for the PostgreSQL-backed
    /// implementation.
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    /// The workload of every user who is carrying something, ordered by
    /// the user's code.
    pub async fn list(&self) -> Result<Vec<WorkloadView>, UsecaseError> {
        let workloads = self.repository.list().await?;
        Ok(workloads
            .into_iter()
            .filter(|workload| !workload.is_empty())
            .map(WorkloadView::from)
            .collect())
    }
}
