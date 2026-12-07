//! The model history: the agent's view as the provider's message list.
//!
//! The list is, in order:
//!
//! 1. the conversation's instructions — one system message;
//! 2. the summary that stands in for a prefix of the branch — a second
//!    system message, when one stands in;
//! 3. one user message per user turn after the cut;
//! 4. each agent turn folded into an assistant message and, where the
//!    turn called tools, the matching tool-result messages.
//!
//! The tool call and the tool result are not optional: a provider
//! replaying a turn that called a tool requires the call and its
//! result to be present and matched, so the transcript is what makes
//! the replay legal.
//!
//! **An error part is not replayed.** It stays in the transcript, where
//! the user can read it, but it has no provider representation.
//!
//! **The last message is the user's newest one.** The runner asks the
//! model with the history's last message and gives it the messages
//! before it, so a history that does not end in a plain user message
//! is refused by the runner rather than sent.

use agent_runner::{HistoryBuilder, ModelHistory};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::http::agent::conversation::{
    ConversationViewResponse, PartKind, PartViewResponse, TurnRole, TurnViewResponse,
};

use super::view::AgentView;

/// The structured payload of a tool call's part.
///
/// The desktop writes this when it records a reply and reads it back
/// when it replays the reply to the model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolCallData {
    /// The call's id — the same id the result answers.
    pub call_id: String,
    /// The tool's name.
    pub name: String,
    /// The arguments the model passed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arguments: Option<Value>,
}

/// The structured payload of a tool result's part.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolResultData {
    /// The call's id — the same id the call carries.
    pub call_id: String,
    /// The tool's name.
    pub name: String,
    /// What the tool returned.
    pub output: String,
}

/// Why the model history could not be assembled.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum HistoryError {
    /// A tool call's part carries no payload the desktop wrote.
    #[error("a tool call's part carries no usable payload")]
    MalformedToolCall,
    /// A tool result's part carries no payload the desktop wrote.
    #[error("a tool result's part carries no usable payload")]
    MalformedToolResult,
    /// A stored tool call carries a name the provider rejects.
    #[error("a stored tool call cannot be replayed: {0}")]
    Tool(#[from] agent_runner::HistoryError),
}

impl From<HistoryError> for crate::http::dto::ApiError {
    fn from(error: HistoryError) -> Self {
        crate::http::dto::ApiError::Http {
            status: 0,
            code: "agent_history_failed".into(),
            message: error.to_string(),
        }
    }
}

/// The conversation's instructions.
///
/// The conversation response has **no** system-prompt field. The
/// instructions are the text of the root **system turn** — the one
/// turn whose role is `System` — read out of the conversation's turns.
pub fn instructions(conversation: &ConversationViewResponse) -> String {
    conversation
        .turns
        .iter()
        .find(|turn| turn.role == TurnRole::System)
        .map(|turn| prose(&turn.parts))
        .unwrap_or_default()
}

/// The runner's history for a conversation's agent's view.
///
/// The instructions come from the conversation's root system turn, the
/// summary from the view, and the turns from the view's cut.
pub fn model_history(
    conversation: &ConversationViewResponse,
    view: &AgentView,
) -> Result<ModelHistory, HistoryError> {
    let mut builder = HistoryBuilder::new().preamble(instructions(conversation));
    if let Some(summary) = &view.summary {
        builder = builder.summary(summary.text.clone());
    }
    for turn in turns_to_replay(view) {
        builder = fold_turn(builder, turn)?;
    }
    Ok(builder.build())
}

/// The turns the model is shown, up to and including the newest user
/// turn.
///
/// The runner asks the model with the history's **last** message and
/// gives it the messages before it, so the last message has to be the
/// user's newest one. A branch that ends with the agent's own reply
/// has no question at its end, so those trailing replies are not
/// replayed: the model would be answering a question it has already
/// answered.
fn turns_to_replay(view: &AgentView) -> &[TurnViewResponse] {
    let turns = view.turns();
    match turns.iter().rposition(|turn| turn.role == TurnRole::User) {
        Some(index) => &turns[..=index],
        None => turns,
    }
}

/// One turn, folded into the history.
fn fold_turn(
    builder: HistoryBuilder,
    turn: &TurnViewResponse,
) -> Result<HistoryBuilder, HistoryError> {
    let mut builder = builder;
    match turn.role {
        TurnRole::User => {
            builder = builder.user(prose(&turn.parts));
        }
        TurnRole::Agent => {
            for replay in paired(replays(&turn.parts)?) {
                builder = match replay {
                    Replay::Text(text) => builder.assistant_text(text),
                    Replay::Reasoning(text) => builder.assistant_reasoning(text),
                    Replay::ToolCall(call) => builder.assistant_tool_call(
                        call.call_id,
                        call.name,
                        call.arguments.unwrap_or(Value::Null),
                    )?,
                    Replay::ToolResult(result) => {
                        builder.tool_result(result.call_id, result.name, result.output)?
                    }
                };
            }
        }
        TurnRole::System => {}
    }
    Ok(builder)
}

/// One part of an agent turn, as the history replays it.
enum Replay {
    /// Text the model wrote.
    Text(String),
    /// Reasoning the model showed.
    Reasoning(String),
    /// A tool the model called.
    ToolCall(ToolCallData),
    /// The result of a called tool.
    ToolResult(ToolResultData),
}

/// The parts of an agent turn, as the history replays them.
///
/// An **error** part is left out: it stays in the transcript, where
/// the user can read it, but it has no provider representation.
fn replays(parts: &[PartViewResponse]) -> Result<Vec<Replay>, HistoryError> {
    let mut replays = Vec::new();
    for part in parts {
        let replay = match part.kind {
            PartKind::Text => part.text.clone().map(Replay::Text),
            PartKind::Reasoning => part.text.clone().map(Replay::Reasoning),
            PartKind::ToolCall => Some(Replay::ToolCall(read_tool_call(part)?)),
            PartKind::ToolResult => Some(Replay::ToolResult(read_tool_result(part)?)),
            PartKind::Error => None,
        };
        if let Some(replay) = replay {
            replays.push(replay);
        }
    }
    Ok(replays)
}

/// The replays a provider can accept.
///
/// A tool call and its result are a pair: the provider requires every
/// call to be answered by its result, and every result to answer a
/// call. A half pair — a reply that failed before its tool answered,
/// or a result whose call the transcript does not hold — is not
/// replayed, because a request carrying one is refused.
fn paired(replays: Vec<Replay>) -> Vec<Replay> {
    let calls: Vec<String> = replays
        .iter()
        .filter_map(|replay| match replay {
            Replay::ToolCall(call) => Some(call.call_id.clone()),
            _ => None,
        })
        .collect();
    let results: Vec<String> = replays
        .iter()
        .filter_map(|replay| match replay {
            Replay::ToolResult(result) => Some(result.call_id.clone()),
            _ => None,
        })
        .collect();
    replays
        .into_iter()
        .filter(|replay| match replay {
            Replay::ToolCall(call) => results.contains(&call.call_id),
            Replay::ToolResult(result) => calls.contains(&result.call_id),
            _ => true,
        })
        .collect()
}

/// The payload of a tool call's part.
fn read_tool_call(part: &PartViewResponse) -> Result<ToolCallData, HistoryError> {
    let data = part.data.as_ref().ok_or(HistoryError::MalformedToolCall)?;
    serde_json::from_value(data.clone()).map_err(|_| HistoryError::MalformedToolCall)
}

/// The payload of a tool result's part.
fn read_tool_result(part: &PartViewResponse) -> Result<ToolResultData, HistoryError> {
    let data = part
        .data
        .as_ref()
        .ok_or(HistoryError::MalformedToolResult)?;
    serde_json::from_value(data.clone()).map_err(|_| HistoryError::MalformedToolResult)
}

/// The text of a turn's prose parts.
fn prose(parts: &[PartViewResponse]) -> String {
    parts
        .iter()
        .filter(|part| part.kind == PartKind::Text)
        .filter_map(|part| part.text.as_deref())
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};
    use serde_json::json;
    use uuid::Uuid;

    use super::*;
    use crate::agent::view::AgentView;
    use crate::http::agent::conversation::{
        PartKind, PartViewResponse, SummaryViewResponse, TurnRole, TurnViewResponse,
    };

    const SYSTEM: &str = "11111111-1111-4111-8111-111111111111";
    const USER_1: &str = "22222222-2222-4222-8222-222222222222";
    const AGENT_1: &str = "33333333-3333-4333-8333-333333333333";
    const USER_2: &str = "44444444-4444-4444-8444-444444444444";

    /// An id the server would hand out.
    fn uuid(value: &str) -> Uuid {
        Uuid::parse_str(value).expect("the id parses")
    }

    /// A text part.
    fn text_part(text: &str) -> PartViewResponse {
        PartViewResponse {
            id: Uuid::nil(),
            ordinal: 0,
            kind: PartKind::Text,
            text: Some(text.to_owned()),
            data: None,
        }
    }

    /// An error part.
    fn error_part(text: &str) -> PartViewResponse {
        PartViewResponse {
            id: Uuid::nil(),
            ordinal: 0,
            kind: PartKind::Error,
            text: None,
            data: Some(json!({ "message": text })),
        }
    }

    /// A tool call's part.
    fn tool_call_part(call_id: &str, name: &str, arguments: Value) -> PartViewResponse {
        PartViewResponse {
            id: Uuid::nil(),
            ordinal: 0,
            kind: PartKind::ToolCall,
            text: None,
            data: Some(json!({
                "callId": call_id,
                "name": name,
                "arguments": arguments,
            })),
        }
    }

    /// A tool result's part.
    fn tool_result_part(call_id: &str, name: &str, output: &str) -> PartViewResponse {
        PartViewResponse {
            id: Uuid::nil(),
            ordinal: 0,
            kind: PartKind::ToolResult,
            text: None,
            data: Some(json!({
                "callId": call_id,
                "name": name,
                "output": output,
            })),
        }
    }

    /// A turn holding the given parts.
    fn turn(turn_id: &str, role: TurnRole, parts: Vec<PartViewResponse>) -> TurnViewResponse {
        TurnViewResponse {
            id: uuid(turn_id),
            parent_turn_id: None,
            role,
            created_at: Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap(),
            parts,
        }
    }

    /// A summary the server would hand out.
    fn summary(upto_turn_id: &str, text: &str) -> SummaryViewResponse {
        SummaryViewResponse {
            id: Uuid::nil(),
            upto_turn_id: uuid(upto_turn_id),
            text: text.to_owned(),
            created_at: Utc.with_ymd_and_hms(2026, 1, 2, 0, 0, 0).unwrap(),
        }
    }

    /// A conversation: the system turn, a question, the reply that
    /// answered it, and the question being asked now.
    fn conversation() -> ConversationViewResponse {
        ConversationViewResponse {
            id: uuid("6f0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11"),
            owner_code: "u1".to_owned(),
            title: "New conversation".to_owned(),
            current_leaf_turn_id: Some(uuid(USER_2)),
            created_at: Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 1, 2, 0, 0, 0).unwrap(),
            turns: vec![
                turn(SYSTEM, TurnRole::System, vec![text_part("Be brief.")]),
                turn(
                    USER_1,
                    TurnRole::User,
                    vec![text_part("what studies exist?")],
                ),
                turn(
                    AGENT_1,
                    TurnRole::Agent,
                    vec![text_part("two studies."), error_part("it broke")],
                ),
                turn(
                    USER_2,
                    TurnRole::User,
                    vec![text_part("and their missions?")],
                ),
            ],
            active_path: vec![uuid(SYSTEM), uuid(USER_1), uuid(AGENT_1), uuid(USER_2)],
            summaries: Vec::new(),
        }
    }

    /// The history's messages, as the provider reads them.
    fn messages(history: &ModelHistory) -> Value {
        serde_json::to_value(history.messages()).expect("the messages serialise")
    }

    #[test]
    fn the_instructions_lead_the_history() {
        let conversation = conversation();
        let view = AgentView::of(&conversation);

        let history = model_history(&conversation, &view).expect("the history assembles");
        let messages = messages(&history);

        assert_eq!(messages[0]["role"], "system");
        assert_eq!(messages[0]["content"], "Be brief.");
    }

    #[test]
    fn the_summary_rides_with_the_instructions() {
        let mut conversation = conversation();
        conversation.summaries = vec![summary(AGENT_1, "what was asked and answered")];
        let view = AgentView::of(&conversation);

        let history = model_history(&conversation, &view).expect("the history assembles");
        let messages = messages(&history);

        // The instructions are the first leading system message and
        // the summary the second: both land in the provider's `system`
        // array.
        assert_eq!(messages[0]["role"], "system");
        assert_eq!(messages[0]["content"], "Be brief.");
        assert_eq!(messages[1]["role"], "system");
        assert_eq!(messages[1]["content"], "what was asked and answered");
    }

    #[test]
    fn the_users_newest_message_is_last() {
        let conversation = conversation();
        let view = AgentView::of(&conversation);

        let history = model_history(&conversation, &view).expect("the history assembles");
        let messages = messages(&history);

        // The runner asks the model with the history's last message,
        // so it has to be the user's newest one.
        let last = messages
            .as_array()
            .expect("the messages are a list")
            .last()
            .expect("the history is not empty");
        assert_eq!(last["role"], "user");
        assert_eq!(last["content"][0]["text"], "and their missions?");
    }

    #[test]
    fn an_error_part_is_not_replayed() {
        let conversation = conversation();
        let view = AgentView::of(&conversation);

        let history = model_history(&conversation, &view).expect("the history assembles");
        let messages = messages(&history);

        // The error stays in the transcript, but the model never sees
        // it: it has no provider representation.
        assert!(
            !messages.to_string().contains("it broke"),
            "the error part reached the model: {messages}"
        );
    }

    #[test]
    fn the_turns_the_summary_covers_are_not_replayed() {
        let mut conversation = conversation();
        conversation.summaries = vec![summary(AGENT_1, "what was asked and answered")];
        let view = AgentView::of(&conversation);

        let history = model_history(&conversation, &view).expect("the history assembles");
        let messages = messages(&history);

        assert!(
            !messages.to_string().contains("what studies exist?"),
            "the question the summary covers reached the model: {messages}"
        );
    }

    #[test]
    fn a_tool_call_and_its_result_are_replayed_as_a_pair() {
        let mut conversation = conversation();
        conversation.turns[2] = turn(
            AGENT_1,
            TurnRole::Agent,
            vec![
                text_part("looking"),
                tool_call_part("call-1", "list_projects", json!({})),
                tool_result_part("call-1", "list_projects", "[]"),
            ],
        );
        let view = AgentView::of(&conversation);

        let history = model_history(&conversation, &view).expect("the history assembles");
        let messages = messages(&history);

        // The call rides in the assistant's message and the result in
        // the message that answers it: a provider replaying the turn
        // needs the pair to be present and matched.
        let assistant = messages
            .as_array()
            .expect("the messages are a list")
            .iter()
            .find(|message| message["role"] == "assistant")
            .expect("the agent's turn is replayed");
        assert_eq!(assistant["content"][1]["type"], "toolcall");
        assert_eq!(assistant["content"][1]["function"]["name"], "list_projects");
        assert_eq!(assistant["content"][1]["function"]["arguments"], json!({}));

        let answered = messages
            .as_array()
            .expect("the messages are a list")
            .iter()
            .find(|message| message["content"][0]["type"] == "toolresult")
            .expect("the tool's result is replayed");
        assert_eq!(answered["content"][0]["call"]["provider"], "call-1");
        assert_eq!(answered["content"][0]["name"], "list_projects");
    }

    #[test]
    fn a_tool_call_without_its_result_is_not_replayed() {
        let mut conversation = conversation();
        conversation.turns[2] = turn(
            AGENT_1,
            TurnRole::Agent,
            vec![tool_call_part("call-1", "list_projects", json!({}))],
        );
        let view = AgentView::of(&conversation);

        let history = model_history(&conversation, &view).expect("the history assembles");
        let messages = messages(&history);

        // Half a pair would make the provider reject the request.
        assert!(
            !messages.to_string().contains("toolcall"),
            "an unanswered tool call reached the model: {messages}"
        );
    }

    #[test]
    fn the_history_holds_one_exchange_per_user_turn() {
        let conversation = conversation();
        let view = AgentView::of(&conversation);

        let history = model_history(&conversation, &view).expect("the history assembles");

        assert_eq!(history.groups(), 2);
    }

    #[test]
    fn a_conversation_without_a_system_turn_has_no_instructions() {
        let mut conversation = conversation();
        conversation.turns[0] = turn(USER_1, TurnRole::User, vec![text_part("hello")]);
        let view = AgentView::of(&conversation);

        let history = model_history(&conversation, &view).expect("the history assembles");
        let messages = messages(&history);

        assert!(
            !messages.to_string().contains("Be brief."),
            "the instructions reached the model without a system turn: {messages}"
        );
    }
}
