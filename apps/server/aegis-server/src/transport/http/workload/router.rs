//! `OpenApiRouter` sub-router for the workload namespace.
//!
//! Mirrors [`mod@crate::transport::http::user::router`] composition but
//! scoped to the `/api/workload/*` prefix. The top-level router
//! composes this via [`OpenApiRouter::nest`] so the workload
//! namespace can grow without inflating `router.rs`.
//!
//! Each `routes!` call registers a single handler. The `routes!`
//! macro panics when two handlers of the same HTTP method appear in
//! the same invocation, so we issue one call per handler.

use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::state::AppState;
use crate::transport::http::workload::handlers;

/// Build the `/api/workload` sub-router.
///
/// The returned `OpenApiRouter<AppState>` is ready to be passed to
/// [`OpenApiRouter::nest`]. The handler is reachable under:
///
/// - `GET    /api/workload`
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(handlers::list))
}
