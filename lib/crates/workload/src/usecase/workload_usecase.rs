use std::collections::BTreeMap;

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
/// The two kinds of workload come from different tables — one is a
/// read across the mission and crf crates' schemas, the other a read
/// across the project crate's — so the repository hands them over
/// separately and the usecase joins them by the person's code. A person
/// who has one kind and not the other is one row, carrying a zero for
/// the kind they have none of.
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
    ///
    /// A user with no unit of either kind is not in the answer: the
    /// page is about people who are carrying something, and the
    /// filtering happens here rather than in the reader.
    pub async fn list(&self) -> Result<Vec<WorkloadView>, UsecaseError> {
        let mission = self.repository.mission_workload().await?;
        let leader = self.repository.leader_workload().await?;

        // Keyed by the person's code so the two kinds join on the one
        // thing they share. A `BTreeMap` keeps the rows ordered by
        // that code, which is what the wire promises.
        let mut rows: BTreeMap<String, (String, i64, i64)> = BTreeMap::new();

        for count in mission {
            let entry = rows
                .entry(count.user_code.clone())
                .or_insert_with(|| (count.user_name.clone(), 0, 0));
            entry.1 = count.count;
        }

        for count in leader {
            let entry = rows
                .entry(count.user_code.clone())
                .or_insert_with(|| (count.user_name.clone(), 0, 0));
            entry.2 = count.count;
        }

        let mut views = Vec::with_capacity(rows.len());
        for (user_code, (user_name, mission_workload, leader_workload)) in rows {
            let workload = Workload::new(user_code, user_name, mission_workload, leader_workload)?;
            if workload.is_empty() {
                continue;
            }
            views.push(WorkloadView::from(workload));
        }

        Ok(views)
    }
}
