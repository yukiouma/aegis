//! `agent-runner` workspace crate.
//!
//! Runs a model turn for the desktop. The crate owns everything that
//! is shaped by the model framework rather than by Aegis: it builds
//! the provider's model from a credential, assembles the provider's
//! message list, converts Aegis tool specifications into provider
//! tools, runs the agent and streams its output as Aegis events,
//! estimates the token cost of a request, and drives the summarization
//! when a request outgrows the context window.
//!
//! It owns **no** Aegis vocabulary. It does not know what a
//! conversation, a turn, a part, a branch or a summary is — those
//! stay in the `agent` crate and in the desktop's mirror of them. A
//! caller outside this crate never names a provider type.
//!
//! This is a **utility crate**, not a business lib crate: there is no
//! domain layer, no usecase layer and no adapter layer, no database
//! schema and no migrations.
//!
//! ## Modules
//!
//! - [`events`] — the event type that crosses the Tauri channel while
//!   a turn runs.
//! - [`history`] — the builder that assembles the provider's message
//!   list, and the history it produces.
//! - [`model`] — the model configuration, and the provider model it
//!   becomes.
//! - [`runner`] — the run itself: the agent, the streaming, and the
//!   summarization.
//! - [`tools`] — the tool specification, and its conversion into a
//!   provider tool.
//!
//! The re-export block at the crate root is added when the types
//! exist; until then the modules are the crate's surface.

pub mod events;
pub mod history;
pub mod model;
pub mod runner;
pub mod tools;
