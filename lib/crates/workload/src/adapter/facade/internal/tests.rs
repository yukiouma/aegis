//! Tests for the outbound-port adapter.
//!
//! The adapter is wired on top of an in-memory `WorkloadRepository`
//! so the public-facing behaviour is exercised without touching
//! infrastructure — and so the adapter's object-safety and
//! `Send + Sync` are locked in.

use async_trait::async_trait;

use apis::workload::{WorkloadApiError, WorkloadService};

use crate::domain::{DomainError, WorkloadCount, WorkloadRepository};
use crate::usecase::WorkloadUsecase;

use super::service::WorkloadServiceImpl;

#[derive(Clone, Default)]
struct MockWorkloadRepository {
    mission: Vec<WorkloadCount>,
    leader: Vec<WorkloadCount>,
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
async fn the_adapter_answers_with_the_workload_of_every_carrier() {
    let repo = MockWorkloadRepository {
        mission: vec![WorkloadCount::new("u1".to_string(), "Alice".to_string(), 3)],
        leader: vec![WorkloadCount::new("u2".to_string(), "Bob".to_string(), 2)],
    };
    let service = WorkloadServiceImpl::new(WorkloadUsecase::new(repo));

    let views = service.list().await.expect("list");

    assert_eq!(views.len(), 2);
    assert_eq!(views[0].user_code, "u1");
    assert_eq!(views[0].user_name, "Alice");
    assert_eq!(views[0].mission_workload, 3);
    assert_eq!(views[0].leader_workload, 0);
    assert_eq!(views[1].user_code, "u2");
    assert_eq!(views[1].mission_workload, 0);
    assert_eq!(views[1].leader_workload, 2);
}

#[tokio::test]
async fn a_repository_failure_becomes_a_repository_error() {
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

    let service = WorkloadServiceImpl::new(WorkloadUsecase::new(FailingRepository));

    let err = service.list().await.unwrap_err();
    assert!(matches!(err, WorkloadApiError::Repository(_)));
}
