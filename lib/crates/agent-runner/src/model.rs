//! The model configuration, and the provider model it becomes.
//!
//! The configuration carries what a credential holds: the base url,
//! the api key, the model id and the context window. Turning it into
//! a provider model honours the base url, so any endpoint speaking
//! the Anthropic **Messages** format works — that format is the only
//! Anthropic wire the framework has, and there is no legacy
//! text-completions provider to opt out of.
//!
//! The api key never leaves the Rust process: the model is built from
//! it here and the provider holds it.
