//! # workload crate
//!
//! Workspace library providing the workload of every user in the
//! system: the **mission workload** — the CRF forms a user is waiting
//! on — and the **leader workload** — the projects a user leads.
//!
//! The crate exposes the three DDD layers as sub-modules for power
//! users (`domain`, `usecase`, `adapter`) and re-exports the public
//! surface at the crate root so consumers can simply write
//!
//! ```no_run
//! use workload::{WorkloadRepo, WorkloadUsecase, Workload, WorkloadView};
//! ```

pub mod adapter;
pub mod domain;
pub mod usecase;

// Re-exports for the documented public surface.
//
// `WorkloadRepo` is the SQLx-backed repository implementation that
// consumers wire into a `WorkloadUsecase`. The domain types and the
// port are re-exported alongside it so consumers who only depend on
// the port can name the trait at the crate root. The error types are
// re-exported so consumers can `match` on them.
pub use adapter::{WorkloadRepo, WorkloadServiceImpl};
pub use domain::{DomainError, Workload, WorkloadCount, WorkloadRepository};
pub use usecase::{UsecaseError, WorkloadUsecase, WorkloadView};
