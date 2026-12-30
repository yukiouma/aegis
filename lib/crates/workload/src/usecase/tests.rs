//! Tests for the usecase layer.
//!
//! A `MockWorkloadRepository` stands in for the SQLx-backed repository
//! so the rules that join the two kinds of workload — and the rule
//! that leaves out the people carrying nothing — can be asserted
//! without a database.

use async_trait::async_trait;

use crate::domain::{DomainError, WorkloadCount, WorkloadRepository};
use crate::usecase::error::UsecaseError;
use crate::usecase::workload_usecase::WorkloadUsecase;

/// The counts the fake repository hands over, one list per kind.
#[derive(Clone, Default)]
struct MockWorkloadRepository {
    mission: Vec<WorkloadCount>,
    leader: Vec<WorkloadCount>,
}

impl MockWorkloadRepository {
    fn with_mission(mut self, counts: &[(&str, &str, i64)]) -> Self {
        self.mission = counts
            .iter()
            .map(|(code, name, count)| {
                WorkloadCount::new((*code).to_string(), (*name).to_string(), *count)
            })
            .collect();
        self
    }

    fn with_leader(mut self, counts: &[(&str, &str, i64)]) -> Self {
        self.leader = counts
            .iter()
            .map(|(code, name, count)| {
                WorkloadCount::new((*code).to_string(), (*name).to_string(), *count)
            })
            .collect();
        self
    }
}

#[async_trait]
impl WorkloadRepository for MockWorkloadRepository {
    async fn mission_workload(&self) -> Result<Vec<WorkloadCount>, DomainError> {
        Ok(self.mission.clone())
    }

    async fn leader_workload(&self) -> Result<Vec<WorkloadCount>, DomainError> {
        Ok(self.leader.clone())
    }
}

#[tokio::test]
async fn a_user_with_only_a_mission_workload_is_in_the_answer() {
    let repo = MockWorkloadRepository::default().with_mission(&[("u1", "Alice", 3)]);
    let usecase = WorkloadUsecase::new(repo);

    let views = usecase.list().await.expect("list");

    assert_eq!(views.len(), 1);
    assert_eq!(views[0].user_code, "u1");
    assert_eq!(views[0].user_name, "Alice");
    assert_eq!(views[0].mission_workload, 3);
    assert_eq!(views[0].leader_workload, 0);
}

#[tokio::test]
async fn a_user_with_only_a_leader_workload_is_in_the_answer() {
    let repo = MockWorkloadRepository::default().with_leader(&[("u1", "Alice", 2)]);
    let usecase = WorkloadUsecase::new(repo);

    let views = usecase.list().await.expect("list");

    assert_eq!(views.len(), 1);
    assert_eq!(views[0].mission_workload, 0);
    assert_eq!(views[0].leader_workload, 2);
}

#[tokio::test]
async fn a_user_with_both_kinds_carries_both_counts() {
    let repo = MockWorkloadRepository::default()
        .with_mission(&[("u1", "Alice", 3)])
        .with_leader(&[("u1", "Alice", 2)]);
    let usecase = WorkloadUsecase::new(repo);

    let views = usecase.list().await.expect("list");

    assert_eq!(views.len(), 1);
    assert_eq!(views[0].mission_workload, 3);
    assert_eq!(views[0].leader_workload, 2);
}

#[tokio::test]
async fn a_user_with_no_units_in_either_kind_is_left_out() {
    // A count of zero is not a unit of work, so the row is dropped even
    // though the repository handed it over.
    let repo = MockWorkloadRepository::default()
        .with_mission(&[("u1", "Alice", 0)])
        .with_leader(&[("u1", "Alice", 0)]);
    let usecase = WorkloadUsecase::new(repo);

    let views = usecase.list().await.expect("list");

    assert!(views.is_empty(), "a user carrying nothing is not a row");
}

#[tokio::test]
async fn the_rows_are_ordered_by_the_user_code() {
    let repo = MockWorkloadRepository::default()
        .with_mission(&[("u3", "Carol", 1), ("u1", "Alice", 1), ("u2", "Bob", 1)])
        .with_leader(&[("u2", "Bob", 1)]);
    let usecase = WorkloadUsecase::new(repo);

    let views = usecase.list().await.expect("list");

    let codes: Vec<&str> = views.iter().map(|v| v.user_code.as_str()).collect();
    assert_eq!(codes, vec!["u1", "u2", "u3"]);
}

#[tokio::test]
async fn a_repository_failure_is_surfaced_as_a_repository_error() {
    struct FailingRepository;

    #[async_trait]
    impl WorkloadRepository for FailingRepository {
        async fn mission_workload(&self) -> Result<Vec<WorkloadCount>, DomainError> {
            Err(DomainError::Repository("boom".to_string()))
        }

        async fn leader_workload(&self) -> Result<Vec<WorkloadCount>, DomainError> {
            Err(DomainError::Repository("boom".to_string()))
        }
    }

    let usecase = WorkloadUsecase::new(FailingRepository);

    let err = usecase.list().await.unwrap_err();
    assert!(matches!(
        err,
        UsecaseError::Repository(DomainError::Repository(_))
    ));
}
