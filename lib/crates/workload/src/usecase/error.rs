use thiserror::Error;

use crate::domain::DomainError;

/// Two-variant error enum returned by every `WorkloadUsecase` method.
/// Adapters can exhaustively match.
///
/// - `Validation(DomainError)` — a domain invariant was violated
///   before the call hit persistence.
/// - `Repository(DomainError)` — the persistence / adapter layer
///   surfaced a failure (including "contract broken upstream" cases).
#[derive(Debug, Error)]
pub enum UsecaseError {
    #[error("validation failed: {0}")]
    Validation(#[source] DomainError),

    #[error("repository failed: {0}")]
    Repository(#[source] DomainError),
}

impl From<DomainError> for UsecaseError {
    /// Maps `DomainError` into `UsecaseError` using the convention
    /// that "contract broken upstream" (i.e. a validating constructor
    /// was bypassed) is `Repository`.
    fn from(err: DomainError) -> Self {
        match err {
            DomainError::EmptyUserCode | DomainError::NegativeWorkload => Self::Validation(err),
            other => Self::Repository(other),
        }
    }
}
