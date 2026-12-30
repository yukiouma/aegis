use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("user code must not be empty")]
    EmptyUserCode,

    #[error("a workload count must not be negative")]
    NegativeWorkload,

    #[error("repository error: {0}")]
    Repository(String),
}
