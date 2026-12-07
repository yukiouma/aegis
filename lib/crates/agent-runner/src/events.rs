//! The event type that crosses the Tauri channel while a turn runs.
//!
//! The event type is an enum with six members, tagged so that the
//! wire carries the member's name alongside its payload:
//!
//! | Member | Carries |
//! | --- | --- |
//! | text delta | the text just written |
//! | reasoning delta | the reasoning just written |
//! | tool call started | the call's id and the tool's name |
//! | tool call finished | the call's id, the tool's name and its output |
//! | completed | the reply's turn id |
//! | failed | a message |
//!
//! The names deliberately mirror the part kinds the transcript
//! already uses (`text`, `reasoning`, `tool_call`, `tool_result`,
//! `error`), so that what the user watches arriving and what the
//! server stores cannot drift apart.
//!
//! A failure **before** the first event is not an event — it
//! rejects the command with the desktop's existing error type. Only
//! a mid-turn failure is a `failed` event.
//!
//! The type is `Serialize` (all that the Tauri channel's `send`
//! requires) and `Clone`.
