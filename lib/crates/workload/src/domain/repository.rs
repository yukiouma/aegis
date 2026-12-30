use async_trait::async_trait;

use super::DomainError;
use super::workload::Workload;

/// Outbound port for reading the workload of every user in the system.
///
/// Implementations live in the adapter layer (e.g. PostgreSQL via
/// `sqlx`). Domain code depends on this trait only; never on concrete
/// repositories.
///
/// The two kinds of workload — the **mission workload** and the
/// **leader workload** — come from different tables: one is a read
/// across the mission and crf crates' schemas, the other a read across
/// the project crate's. They arrive in one row per person, because
/// they are two numbers about the same person.
#[async_trait]
pub trait WorkloadRepository: Send + Sync {
    /// The workload of every person who is carrying something.
    ///
    /// A person with no unit of either kind is not in the answer.
    async fn list(&self) -> Result<Vec<Workload>, DomainError>;
}
