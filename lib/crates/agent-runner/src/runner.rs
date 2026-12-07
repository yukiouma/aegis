//! The run: the agent, the streaming, and the summarization.
//!
//! A run takes the model configuration, the model history, the tool
//! specifications and a sink, runs the agent, and streams the turn's
//! events into the sink as they happen. The agent runs the tool loop
//! itself — the results are not fed back by hand — and the provider's
//! answer together with the tool calls and their results come back
//! with the run, so the caller can persist them.
//!
//! The summarization runs before the request is made, when the
//! estimated cost of the request plus the reserve for the model's own
//! reply exceeds the context window. The summary is written by the
//! conversation's own model, and the result says which group the cut
//! lands at — the caller owns the turn ids and persists the summary.
