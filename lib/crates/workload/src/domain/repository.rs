use async_trait::async_trait;

use super::DomainError;

/// One kind of workload, counted for one person.
///
/// The count is a number of units: pending CRF forms for the mission
/// workload, projects led for the leader workload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkloadCount {
    pub user_code: String,
    pub user_name: String,
    pub count: i64,
}

impl WorkloadCount {
    /// Build a count for one person.
    pub fn new(user_code: String, user_name: String, count: i64) -> Self {
        Self {
            user_code,
            user_name,
            count,
        }
    }
}

/// Outbound port for reading the workload of every user in the system.
///
/// Implementations live in the adapter layer (e.g. PostgreSQL via
/// `sqlx`). Domain code depends on this trait only; never on concrete
/// repositories.
///
/// The two counts are read separately because they come from
/// different tables: the mission workload is a read across the mission
/// and crf crates' schemas, the leader workload a read across the
/// project crate's. The usecase joins them by the person's code.
#[async_trait]
pub trait WorkloadRepository: Send + Sync {
    /// The mission workload of every person who has one: the CRF forms
    /// of the active CRF version that they are waiting on.
    async fn mission_workload(&self) -> Result<Vec<WorkloadCount>, DomainError>;

    /// The leader workload of every person who has one: the active
    /// projects whose team they lead.
    async fn leader_workload(&self) -> Result<Vec<WorkloadCount>, DomainError>;
}
