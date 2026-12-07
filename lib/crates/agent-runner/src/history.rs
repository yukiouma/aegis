//! The provider's message list, and the builder that assembles it.
//!
//! The builder is the seam: no caller outside this crate ever names
//! a provider type. It offers the preamble (the conversation's
//! instructions), the summary (which stands in for a prefix of the
//! branch), one user message, the assistant's text and reasoning, a
//! tool call and its matching tool result.
//!
//! The builder keeps **groups**: a user message starts a new group
//! and the assistant and tool methods add to the current one. A group
//! is one exchange, and it is what lets the summarization say
//! *which* turns to cut.
//!
//! The history it produces owns the finished message list and offers
//! the token estimate of the request, the number of exchanges it
//! holds, and the prefix that has to go for the rest to fit a budget.
//!
//! The summary is a **second leading system message**: the runner
//! puts the preamble at the head of the history and the summary
//! immediately after it, so both land in the provider's `system`
//! array.
