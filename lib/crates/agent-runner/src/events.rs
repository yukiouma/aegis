//! The event type that crosses the Tauri channel while a turn runs.
//!
//! The event type is an enum with **eight** members, tagged so that the
//! wire carries the member's name alongside its payload:
//!
//! | Member | Carries |
//! | --- | --- |
//! | started | the conversation's id and the reply's turn id |
//! | text delta | the text just written |
//! | reasoning delta | the reasoning just written |
//! | tool call started | the call's id, the tool's name and the arguments |
//! | tool call finished | the call's id, the tool's name and its output |
//! | completed | the reply's turn id |
//! | cancelled | the reply's turn id |
//! | failed | a message |
//!
//! **Every turn begins with the `started` event, and it is always the
//! first one.** It carries the two ids the frontend cannot know before
//! the turn runs: the conversation's — which the desktop may have
//! created for this turn — and the reply's turn id. The chat runtime
//! opens the reply against the right conversation as it starts, so it
//! needs both before the first token arrives.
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

use serde::{Deserialize, Serialize};

/// One event of a running turn.
///
/// The wire carries the member's name under `type`, and the member's
/// payload beside it: `{"type": "textDelta", "text": "…"}`. The names
/// are camelCase, as the desktop's own wire is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum AgentEvent {
    /// The turn has started.
    ///
    /// It is always the first event of a turn, and it carries the two
    /// ids the frontend cannot know before the turn runs: the
    /// conversation's — which the desktop may have created for this
    /// turn — and the reply's own turn id.
    Started {
        /// The conversation the reply belongs to.
        conversation_id: String,
        /// The reply's own turn id.
        turn_id: String,
    },

    /// The text the model has just written.
    TextDelta {
        /// The text just written.
        text: String,
    },

    /// The reasoning the model has just written.
    ReasoningDelta {
        /// The reasoning just written.
        text: String,
    },

    /// The model has called a tool.
    ToolCallStarted {
        /// The call's id — the same id the result answers.
        call_id: String,
        /// The tool's name.
        name: String,
        /// The arguments the model passed.
        ///
        /// The object the model wrote, as it wrote it: a tool the
        /// model called with no arguments carries an empty object. The
        /// user reads these — a call whose arguments are hidden is a
        /// call they cannot trust.
        arguments: serde_json::Value,
    },

    /// A called tool has answered.
    ToolCallFinished {
        /// The call's id, as the `tool call started` event carried it.
        call_id: String,
        /// The tool's name.
        name: String,
        /// What the tool returned.
        output: String,
    },

    /// The turn has finished.
    Completed {
        /// The reply's own turn id.
        turn_id: String,
    },

    /// The turn has failed.
    ///
    /// A failure **before** the first event is not an event: it
    /// rejects the command instead.
    Failed {
        /// What went wrong.
        message: String,
    },

    /// The turn was stopped.
    ///
    /// A stop is not a failure: the user asked for it. The reply ends
    /// as cancelled rather than errored, and the answer that had
    /// arrived stays in the transcript.
    Cancelled {
        /// The reply's own turn id.
        turn_id: String,
    },
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::AgentEvent;

    #[test]
    fn started_carries_the_conversation_and_the_turn() {
        let event = AgentEvent::Started {
            conversation_id: "conv-1".to_owned(),
            turn_id: "turn-1".to_owned(),
        };

        assert_eq!(
            serde_json::to_value(&event).unwrap(),
            json!({
                "type": "started",
                "conversationId": "conv-1",
                "turnId": "turn-1",
            })
        );
    }

    #[test]
    fn the_deltas_carry_the_text_just_written() {
        assert_eq!(
            serde_json::to_value(AgentEvent::TextDelta {
                text: "hello".to_owned(),
            })
            .unwrap(),
            json!({"type": "textDelta", "text": "hello"})
        );
        assert_eq!(
            serde_json::to_value(AgentEvent::ReasoningDelta {
                text: "thinking".to_owned(),
            })
            .unwrap(),
            json!({"type": "reasoningDelta", "text": "thinking"})
        );
    }

    #[test]
    fn a_tool_call_is_announced_and_then_reported_with_its_output() {
        assert_eq!(
            serde_json::to_value(AgentEvent::ToolCallStarted {
                call_id: "call-1".to_owned(),
                name: "list_projects".to_owned(),
                arguments: json!({ "limit": 10 }),
            })
            .unwrap(),
            json!({
                "type": "toolCallStarted",
                "callId": "call-1",
                "name": "list_projects",
                "arguments": { "limit": 10 },
            })
        );
        assert_eq!(
            serde_json::to_value(AgentEvent::ToolCallFinished {
                call_id: "call-1".to_owned(),
                name: "list_projects".to_owned(),
                output: "[]".to_owned(),
            })
            .unwrap(),
            json!({
                "type": "toolCallFinished",
                "callId": "call-1",
                "name": "list_projects",
                "output": "[]",
            })
        );
    }

    #[test]
    fn the_turn_ends_with_the_turn_id_or_a_message() {
        assert_eq!(
            serde_json::to_value(AgentEvent::Completed {
                turn_id: "turn-1".to_owned(),
            })
            .unwrap(),
            json!({"type": "completed", "turnId": "turn-1"})
        );
        assert_eq!(
            serde_json::to_value(AgentEvent::Failed {
                message: "the provider refused".to_owned(),
            })
            .unwrap(),
            json!({"type": "failed", "message": "the provider refused"})
        );
    }

    #[test]
    fn a_stopped_turn_carries_the_turn_id() {
        assert_eq!(
            serde_json::to_value(AgentEvent::Cancelled {
                turn_id: "turn-1".to_owned(),
            })
            .unwrap(),
            json!({"type": "cancelled", "turnId": "turn-1"})
        );
    }

    #[test]
    fn every_member_is_tagged_with_its_own_name() {
        let events = [
            AgentEvent::Started {
                conversation_id: "c".to_owned(),
                turn_id: "t".to_owned(),
            },
            AgentEvent::TextDelta {
                text: "t".to_owned(),
            },
            AgentEvent::ReasoningDelta {
                text: "t".to_owned(),
            },
            AgentEvent::ToolCallStarted {
                call_id: "c".to_owned(),
                name: "n".to_owned(),
                arguments: json!({}),
            },
            AgentEvent::ToolCallFinished {
                call_id: "c".to_owned(),
                name: "n".to_owned(),
                output: "o".to_owned(),
            },
            AgentEvent::Completed {
                turn_id: "t".to_owned(),
            },
            AgentEvent::Failed {
                message: "m".to_owned(),
            },
            AgentEvent::Cancelled {
                turn_id: "t".to_owned(),
            },
        ];
        let tags: Vec<String> = events
            .iter()
            .map(|event| {
                serde_json::to_value(event).unwrap()["type"]
                    .as_str()
                    .unwrap()
                    .to_owned()
            })
            .collect();

        assert_eq!(
            tags,
            vec![
                "started",
                "textDelta",
                "reasoningDelta",
                "toolCallStarted",
                "toolCallFinished",
                "completed",
                "failed",
                "cancelled",
            ]
        );
    }
}
