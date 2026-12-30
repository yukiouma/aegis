//! HTTP transport for the workload namespace.
//!
//! Hosts the `apis::workload::WorkloadService` handler under
//! `/api/workload`. The handler requires a valid
//! `Authorization: Bearer <token>` header — verification is done by
//! the [`AuthClaims`](crate::transport::http::auth::middleware::AuthClaims)
//! extractor from the sibling `auth/` module.
//!
//! It is deliberately **not** gated on the account role. The
//! requirement says the workload page is for an administrator or a
//! root user, and the desktop enforces that on its own side: the
//! Management section is only in the sidebar for those two roles, and
//! the route under it turns away anybody else before the page
//! renders. The server does not repeat the check, so any signed-in
//! caller who can reach the application can read the whole system's
//! workload. That is a decision, not an oversight, and the handler's
//! test says so out loud.
//!
//! The router here is an `OpenApiRouter<AppState>` composed from the
//! per-handler `routes!()` registrations; the top-level
//! [`mod@crate::transport::http::router`] nests it under
//! `/api/workload`.

pub mod handlers;
pub mod router;

pub use router::router;
