//! Tests for the usecase layer.
//!
//! A `MockWorkloadRepository` stands in for the SQLx-backed repository
//! so the rule that leaves out the people carrying nothing can be
//! asserted without a database.

use async_trait::async_trait;

use crate::domain::{DomainError, Workload, WorkloadRepository};
use crate::usecase::error::UsecaseError;
use crate::usecase::workload_usecase::WorkloadUsecase;

/// The rows the fake repository hands over.
#[derive(Clone, Default)]
struct MockWorkloadRepository {
    workloads: Vec<Workload>,
}

impl MockWorkloadRepository {
    fn with(workloads: Vec<Workload>) -> Self {
        Self { workloads }
    }
}

#[async_trait]
impl WorkloadRepository for MockWorkloadRepository {
    async fn list(&self) -> Result<Vec<Workload>, DomainError> {
        Ok(self.workloads.clone())
    }
}

/// A workload for one person.
fn workload(code: &str, name: &str, mission: i64, leader: i64) -> Workload {
    Workload::new(code.to_string(), name.to_string(), mission, leader)
        .expect("a code and two counts are a workload")
}

#[tokio::test]
async fn a_user_with_only_a_mission_workload_is_in_the_answer() {
    let repo = MockWorkloadRepository::with(vec![workload("u1", "Alice", 3, 0)]);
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
    let repo = MockWorkloadRepository::with(vec![workload("u1", "Alice", 0, 2)]);
    let usecase = WorkloadUsecase::new(repo);

    let views = usecase.list().await.expect("list");

    assert_eq!(views.len(), 1);
    assert_eq!(views[0].mission_workload, 0);
    assert_eq!(views[0].leader_workload, 2);
}

#[tokio::test]
async fn a_user_with_both_kinds_carries_both_counts() {
    let repo = MockWorkloadRepository::with(vec![workload("u1", "Alice", 3, 2)]);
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
    let repo = MockWorkloadRepository::with(vec![workload("u1", "Alice", 0, 0)]);
    let usecase = WorkloadUsecase::new(repo);

    let views = usecase.list().await.expect("list");

    assert!(views.is_empty(), "a user carrying nothing is not a row");
}

#[tokio::test]
async fn a_repository_failure_is_surfaced_as_a_repository_error() {
    struct FailingRepository;

    #[async_trait]
    impl WorkloadRepository for FailingRepository {
        async fn list(&self) -> Result<Vec<Workload>, DomainError> {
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
