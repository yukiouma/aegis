//! The tool specification, and its conversion into a provider tool.
//!
//! The tool's trait requires a compile-time constant name, so a
//! generic wrapper cannot implement it. This crate therefore exposes
//! its **own** neutral tool shape and converts it to the provider's
//! dynamic tool internally, so no caller outside the crate ever names
//! a provider type.
//!
//! A tool specification carries the name and the description the
//! model sees, the JSON schema of its arguments, and an async handler
//! that takes the model's JSON arguments and returns the tool's JSON
//! result. A tool failure is a **message** the model can act on, not
//! a transport error's debug form — the full detail stays in the log.
