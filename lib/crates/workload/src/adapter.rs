//! Adapter layer.
//!
//! Houses the persistence adapter that implements the
//! `WorkloadRepository` port defined in the domain layer, plus the
//! outbound port adapter (the `WorkloadService` facade) that adapts
//! the usecase layer to the API-facing trait defined in another
//! workspace crate.
//!
//! Storage-specific implementations live under
//! `persistence/<backend>/`. API-facing adapters live under `facade/`.

mod facade;
mod persistence;

pub use facade::WorkloadServiceImpl;
pub use persistence::postgres::WorkloadRepo;
