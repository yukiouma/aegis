//! Outbound-port adapters that sit on top of the usecase.
//!
//! Today this module hosts a single implementation — the
//! [`WorkloadServiceImpl`](service::WorkloadServiceImpl) that adapts
//! `workload::WorkloadUsecase` to `apis::workload::WorkloadService`.
//! The adapter is generic over the persistence port, so the same impl
//! serves every storage backend.

mod service;

pub use service::WorkloadServiceImpl;

#[cfg(test)]
mod tests;
