//! The desktop's agent module: the one place the desktop orchestrates
//! rather than proxies.
//!
//! Everything else in the desktop's Rust side is a shim over the
//! server's http layer. This module is the exception, and ADR 0010
//! records why: the desktop calls the model itself, so the api key
//! travels from the server to the client process and the provider's
//! message list is the desktop's business.
//!
//! The module holds:
//!
//! - [`view`] — the agent's view: the summary that stands in for a
//!   prefix of the branch, and the turns after the cut.
//! - [`history`] — the model history: the agent's view as the
//!   provider's message list.
//! - [`tools`] — the general tool wrapper, and the two read-only tools
//!   the agent ships with.
//!
//! The turn itself — persisting the user's turn, running the model and
//! persisting the reply — is `turn`, which the turn ticket adds.

// The turn — the desktop's only caller of this module — lands in the
// next ticket, so nothing calls into the module yet and the dead-code
// lint would report every part of it. The allowance is dropped when
// the turn lands.
#[allow(dead_code)]
pub mod history;
#[allow(dead_code)]
pub mod tools;
#[allow(dead_code)]
pub mod view;
