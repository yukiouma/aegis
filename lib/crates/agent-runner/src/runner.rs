//! The run: the agent, the streaming, and the summarization.
//!
//! A run takes the model configuration, the model history, the tool
//! specifications and a sink, runs the agent, and streams the turn's
//! events into the sink as they happen. The agent runs the tool loop
//! itself — the results are not fed back by hand — and the provider's
//! answer together with the tool calls and their results come back
//! with the run, so the caller can persist them.
//!
//! The **history** the run is given carries the conversation's
//! instructions as its first message, so the agent is built **without a
//! preamble of its own**: an agent preamble as well would send the
//! instructions twice.
//!
//! The run asks the model with the history's last message — the user's
//! newest — and gives the agent the messages before it, so the
//! instructions and the summary lead the request and the question ends
//! it.
//!
//! The summarization runs before the request is made, when the
//! estimated cost of the request plus the reserve for the model's own
//! reply exceeds the context window. The summary is written by the
//! conversation's own model, and the result says which group the cut
//! lands at — the caller owns the turn ids and persists the summary.
//!
//! The module holds the window arithmetic ([`context_window`],
//! [`fits`], [`cut_for`]), the summarization ([`summarize`]), the run
//! itself ([`run`]), and what a run produced ([`RunOutcome`],
//! [`RunResult`], [`RunPart`]).

use futures::StreamExt;
use rig::agent::{AgentBuilder, MultiTurnStreamItem, PromptResponse};
use rig::completion::CompletionRequest;
use rig::memory::{SUMMARIZATION_SYSTEM_PROMPT, serialize_conversation};
use rig::message::{AssistantContent, Message, ToolResult, UserContent};
use rig::streaming::{Item, StreamEvent};

use crate::events::AgentEvent;
use crate::history::{Cut, ModelHistory};
use crate::model::ModelConfig;
use crate::tools::{ToolError, ToolSpec};

/// The window a credential with no measured context window is assumed
/// to have.
///
/// A window assumed too large means the provider rejects the request
/// outright; a window assumed too small only means the conversation is
/// summarized earlier than it had to be. A lossy conversation is better
/// than a failed one.
pub const DEFAULT_CONTEXT_WINDOW: u32 = 32_000;

/// The tokens kept free for the model's own reply.
///
/// The request may not use more than the window less this reserve: the
/// estimate is an estimate, and the reply is what the window is for.
pub const REPLY_RESERVE_TOKENS: u64 = 4_096;

/// How many times the agent may call the model in one turn.
///
/// The agent runs the tool loop itself: a turn is the model answering,
/// or the model calling a tool and answering with its result.
pub const DEFAULT_MAX_TURNS: usize = 8;

/// What the summary request asks the model for.
///
/// The framework's own summarization prompt is the system message; this
/// is the instruction that says what is to be summarized.
const SUMMARY_INSTRUCTIONS: &str = "\
The conversation above is the older part of a branch, and it is about to
leave the model's context. Write the summary that will stand in for it.

Account for: what was asked, what was decided and why, what was found,
what was changed, and what is still to be done. Keep the exact names,
ids, paths, numbers and error messages the conversation used — a later
reader cannot recover them.

Write the summary only. Do not continue the conversation, do not answer
it, and do not ask a question.";

/// The window a request is measured against.
///
/// The credential's own window when it has one, and the assumed one
/// when it has not.
pub fn context_window(config: &ModelConfig) -> u64 {
    u64::from(config.context_window.unwrap_or(DEFAULT_CONTEXT_WINDOW))
}

/// Whether a request of `estimated_tokens` fits `window`.
///
/// The model's own reply is kept free: the request may use the window,
/// but the reply needs what is left of it.
pub fn fits(window: u64, estimated_tokens: u64) -> bool {
    estimated_tokens.saturating_add(REPLY_RESERVE_TOKENS) <= window
}

/// The prefix of the history that has to go for the request to fit the
/// window.
///
/// `None` when the history already fits, and when it holds no exchange
/// to drop — the instructions and the summary alone, which no summary
/// can replace.
pub fn cut_for(window: u64, history: &ModelHistory) -> Option<Cut> {
    if fits(window, history.estimate_tokens()) {
        return None;
    }
    history.cut(window.saturating_sub(REPLY_RESERVE_TOKENS))
}

/// The summarization a history needed before the request could be made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summarization {
    /// The index of the first exchange that survives the cut.
    ///
    /// The dropped prefix is the exchanges `0..group_index`, so the
    /// exchange before it — `group_index - 1` — is the one the summary
    /// covers through. The caller owns the turn ids: it turns
    /// `group_index - 1` into the id of the turn it holds, and persists
    /// the summary against it.
    pub group_index: usize,
    /// The summary the model wrote.
    pub text: String,
}

/// One part of the model's reply.
#[derive(Debug, Clone, PartialEq)]
pub enum RunPart {
    /// Text the model wrote.
    Text {
        /// The text.
        text: String,
    },
    /// Reasoning the model showed.
    Reasoning {
        /// The reasoning.
        text: String,
    },
    /// A tool the model called.
    ToolCall {
        /// The call's id — the same id the result answers.
        call_id: String,
        /// The tool's name.
        name: String,
        /// The arguments the model passed.
        arguments: serde_json::Value,
    },
    /// The result of a called tool.
    ToolResult {
        /// The call's id.
        call_id: String,
        /// The tool's name.
        name: String,
        /// What the tool returned.
        output: String,
    },
}

/// What a run produced: the model's answer, and the parts of the reply.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunResult {
    /// The model's answer: the text of the turn that finished the run.
    pub text: String,
    /// The parts of the reply, in the order the model produced them.
    pub parts: Vec<RunPart>,
}

/// How a run ended.
#[derive(Debug, Clone, PartialEq)]
pub enum RunOutcome {
    /// The turn finished: the model answered.
    Completed(RunResult),
    /// The turn failed part way through.
    ///
    /// The failure has already been reported to the sink as a `failed`
    /// event. What the turn had produced before it failed is kept, so
    /// the caller can persist what the user can already see.
    Failed {
        /// What went wrong.
        message: String,
        /// What the turn had produced before it failed.
        partial: RunResult,
    },
}

/// Why a run could not be made.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RunError {
    /// A tool's specification was refused by the framework, so the tool
    /// was never registered and the run never started.
    #[error("a tool was refused: {0}")]
    Tool(#[from] ToolError),
    /// The history holds no message for the turn to answer.
    #[error("the history holds no user message for the turn to answer")]
    NoPrompt,
    /// The sink refused an event, so the run stopped where it was.
    #[error("the sink refused an event: {0}")]
    Sink(String),
    /// The summary could not be written, so the request could not be
    /// made against the shortened branch.
    #[error("the summary could not be written: {0}")]
    Summary(String),
}

/// Summarize the older part of the branch, when the request does not
/// fit the window.
///
/// `None` when the history already fits the window, and when it holds
/// no exchange to drop.
///
/// The summary is written by the conversation's own model: it is asked
/// to account for the turns that are about to be dropped, and its
/// answer becomes the summary's text. The result says which group the
/// cut lands at, and the caller turns that index into the turn id it
/// owns — it rebuilds the history against the shortened branch and
/// persists the summary, keyed by the turn it covers through.
pub async fn summarize(
    config: &ModelConfig,
    history: &ModelHistory,
) -> Result<Option<Summarization>, RunError> {
    let window = context_window(config);
    let Some(cut) = cut_for(window, history) else {
        return Ok(None);
    };
    let text = write_summary(config, &cut.messages).await?;
    Ok(Some(Summarization {
        group_index: cut.group_index,
        text,
    }))
}

/// The run.
///
/// The agent is built **without a preamble**: the history already
/// carries the conversation's instructions as its first message, and an
/// agent preamble as well would send the instructions twice.
///
/// The events go into `sink` as they happen. The `started` event is
/// **not** one of them: the caller sends it, because it carries the
/// conversation's id and the reply's turn id, which the caller owns.
/// `turn_id` is that same turn id, when the caller has one: the
/// completion event carries it, and carries the empty string when the
/// caller has none.
///
/// The outcome says how the run ended. An error is a failure **before
/// the turn could start** — a refused tool, a history with nothing to
/// answer — and nothing was streamed then. A failure *during* the turn
/// is reported to the sink as a `failed` event and comes back as
/// [`RunOutcome::Failed`].
///
/// The runner does not know what the caller has already sent, so it
/// leaves the error to the caller: a caller that has sent its
/// `started` event decides whether the error becomes a `failed` event
/// of its own or a rejection.
pub async fn run<S>(
    config: &ModelConfig,
    history: &ModelHistory,
    tools: Vec<ToolSpec>,
    turn_id: Option<&str>,
    mut sink: S,
) -> Result<RunOutcome, RunError>
where
    S: FnMut(AgentEvent) -> Result<(), String> + Send,
{
    let (prompt, prior) = split_prompt(history)?;
    let dynamic_tools = crate::tools::into_dynamic_tools(tools)?;
    let agent = AgentBuilder::new(config.model())
        .dynamic_tools(dynamic_tools)
        .default_max_turns(DEFAULT_MAX_TURNS)
        .build();

    // The history carries the conversation's instructions as its first
    // message, so the agent is given no preamble of its own: the
    // instructions would travel twice.
    let mut stream = agent
        .prompt(prompt)
        .history(prior)
        .without_preamble()
        .stream();

    let mut result = RunResult::default();
    let mut answered = false;

    while let Some(item) = stream.next().await {
        let item = match item {
            Ok(item) => item,
            Err(error) => {
                let message = error.to_string();
                sink(AgentEvent::Failed {
                    message: message.clone(),
                })
                .map_err(RunError::Sink)?;
                return Ok(RunOutcome::Failed {
                    message,
                    partial: result,
                });
            }
        };
        if let MultiTurnStreamItem::FinalResponse(response) = &item {
            result = run_result(response);
            answered = true;
        }
        if let Some(event) = event_for(&item, turn_id) {
            sink(event).map_err(RunError::Sink)?;
        }
    }

    if !answered {
        let message = "the run ended without an answer".to_owned();
        sink(AgentEvent::Failed {
            message: message.clone(),
        })
        .map_err(RunError::Sink)?;
        return Ok(RunOutcome::Failed {
            message,
            partial: result,
        });
    }

    Ok(RunOutcome::Completed(result))
}

/// The message the run asks with, and the history that precedes it.
///
/// The history ends with the message the turn answers — the user's
/// newest message. The run asks the model with it and gives the agent
/// the messages before it, so the conversation's instructions and the
/// summary lead the request and the question ends it.
fn split_prompt(history: &ModelHistory) -> Result<(Message, Vec<Message>), RunError> {
    let messages = history.messages();
    let Some((last, prior)) = messages.split_last() else {
        return Err(RunError::NoPrompt);
    };
    if !is_user_turn(last) {
        return Err(RunError::NoPrompt);
    }
    Ok((last.clone(), prior.to_vec()))
}

/// Whether the message is the user's own: a user message that carries no
/// tool result.
fn is_user_turn(message: &Message) -> bool {
    let Message::User { content } = message else {
        return false;
    };
    !content
        .iter()
        .any(|item| matches!(item, UserContent::ToolResult(_)))
}

/// The event one item of the framework's turn stream carries.
///
/// The **call** is reported when the model has made it — every call it
/// makes is reported, and always before the result that answers it.
/// `None` for the items that carry no event of their own: the usage
/// reports, the live tool output, the committed calls and the retried
/// turns.
fn event_for(item: &MultiTurnStreamItem, turn_id: Option<&str>) -> Option<AgentEvent> {
    match item {
        MultiTurnStreamItem::StreamAssistantItem(Item::Event(event)) => match event {
            StreamEvent::Text { text, .. } => Some(AgentEvent::TextDelta { text: text.clone() }),
            StreamEvent::Reasoning { text, .. } => {
                Some(AgentEvent::ReasoningDelta { text: text.clone() })
            }
            _ => None,
        },
        MultiTurnStreamItem::ToolCall { tool_call } => Some(AgentEvent::ToolCallStarted {
            call_id: tool_call.id.to_string(),
            name: tool_call.function.name.as_str().to_owned(),
        }),
        MultiTurnStreamItem::ToolResult { tool_result } => Some(AgentEvent::ToolCallFinished {
            call_id: tool_result.call.to_string(),
            name: tool_result.name.as_str().to_owned(),
            output: result_text(tool_result),
        }),
        MultiTurnStreamItem::FinalResponse(_) => Some(AgentEvent::Completed {
            turn_id: turn_id.unwrap_or_default().to_owned(),
        }),
        _ => None,
    }
}

/// What the run produced: the model's answer and the parts of the reply.
///
/// The run's own transcript is the record: the assistant's text, its
/// reasoning, the tools it called and the results that answered them,
/// in the order the model produced them. The user's own message is not
/// part of the reply and is left out.
fn run_result(response: &PromptResponse) -> RunResult {
    let mut parts = Vec::new();
    for message in response.messages() {
        match message {
            Message::Assistant(turn) => {
                for content in &turn.content {
                    match content {
                        AssistantContent::Text(text) => {
                            parts.push(RunPart::Text {
                                text: text.text.clone(),
                            });
                        }
                        AssistantContent::Reasoning(reasoning) => {
                            parts.push(RunPart::Reasoning {
                                text: reasoning.text.clone(),
                            });
                        }
                        AssistantContent::ToolCall(call) => {
                            parts.push(RunPart::ToolCall {
                                call_id: call.id.to_string(),
                                name: call.function.name.as_str().to_owned(),
                                arguments: call.function.arguments_value(),
                            });
                        }
                        _ => {}
                    }
                }
            }
            Message::User { content } => {
                for item in content {
                    let UserContent::ToolResult(result) = item else {
                        continue;
                    };
                    parts.push(RunPart::ToolResult {
                        call_id: result.call.to_string(),
                        name: result.name.as_str().to_owned(),
                        output: result_text(result),
                    });
                }
            }
            Message::System { .. } => {}
        }
    }
    RunResult {
        text: response.output(),
        parts,
    }
}

/// What a tool's result says, as the model reads it.
///
/// A result the tool wrote as JSON reads as its JSON text, and a
/// failure reads as the tool's own message — the framework's default
/// mapping, which would replace it with a kind-level placeholder, is
/// not what the conversion does.
fn result_text(result: &ToolResult) -> String {
    result
        .content
        .iter()
        .map(|content| content.to_text("[an image]"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The summary the model wrote for the messages that are about to be
/// dropped.
async fn write_summary(config: &ModelConfig, messages: &[Message]) -> Result<String, RunError> {
    let prompt = format!(
        "<conversation>\n{}\n</conversation>\n\n{}",
        serialize_conversation(messages),
        SUMMARY_INSTRUCTIONS,
    );
    let request =
        CompletionRequest::new(Message::user(prompt)).preamble(SUMMARIZATION_SYSTEM_PROMPT);
    let model = config.model();
    let response = model
        .call(request)
        .await
        .map_err(|error| RunError::Summary(error.to_string()))?;
    let text = AssistantContent::concat_text(&response.choice);
    let text = text.trim();
    if text.is_empty() {
        return Err(RunError::Summary("the model wrote no summary".to_owned()));
    }
    Ok(text.to_owned())
}

#[cfg(test)]
mod tests {
    use rig::agent::MultiTurnStreamItem;
    use rig::message::{
        AssistantContent, AssistantMessage, CallId, Message, ToolCall, ToolFunction, ToolName,
        ToolResult, ToolResultContent,
    };
    use rig::streaming::{Item, Part, StreamEvent};
    use serde_json::json;

    use super::{
        DEFAULT_CONTEXT_WINDOW, REPLY_RESERVE_TOKENS, RunPart, context_window, cut_for, event_for,
        fits,
    };
    use crate::events::AgentEvent;
    use crate::history::HistoryBuilder;
    use crate::model::ModelConfig;

    /// A credential the way the server hands one over.
    fn config(context_window: Option<u32>) -> ModelConfig {
        ModelConfig {
            base_url: "http://localhost:11434/v1".to_owned(),
            api_key: "sk-secret".to_owned(),
            model_id: "qwen3-coder".to_owned(),
            context_window,
        }
    }

    /// A branch of two exchanges, with the conversation's instructions.
    fn branch() -> crate::history::ModelHistory {
        HistoryBuilder::new()
            .preamble("instructions")
            .user("one")
            .assistant_text("first")
            .user("two")
            .assistant_text("second")
            .build()
    }

    #[test]
    fn an_unmeasured_credential_is_assumed_to_have_a_small_window() {
        assert_eq!(context_window(&config(None)), 32_000);
        assert_eq!(DEFAULT_CONTEXT_WINDOW, 32_000);
    }

    #[test]
    fn a_measured_credential_keeps_its_own_window() {
        assert_eq!(context_window(&config(Some(200_000))), 200_000);
    }

    #[test]
    fn the_models_own_reply_is_kept_free() {
        // A request that uses the whole window does not fit: the reply
        // needs the reserve.
        assert!(!fits(32_000, 32_000));
        // One token short of the window, less the reserve, fits exactly.
        assert!(fits(32_000, 32_000 - REPLY_RESERVE_TOKENS));
        // One token more does not.
        assert!(!fits(32_000, 32_000 - REPLY_RESERVE_TOKENS + 1));
    }

    #[test]
    fn a_history_that_fits_needs_no_cut() {
        let history = branch();
        let window = history.estimate_tokens() + REPLY_RESERVE_TOKENS;

        assert!(cut_for(window, &history).is_none());
    }

    #[test]
    fn the_run_can_be_driven_from_a_task() {
        fn assert_send<T: Send>(_: T) {}

        // The desktop drives the run from a spawned task, so the future
        // it awaits has to be `Send`.
        let config = config(None);
        let history = branch();
        let future = super::run(
            &config,
            &history,
            Vec::new(),
            Some("turn-1"),
            |_event: AgentEvent| Ok::<(), String>(()),
        );

        assert_send(future);
    }

    #[test]
    fn the_cut_lands_at_the_first_exchange_that_survives() {
        let history = branch();
        let window = history.estimate_tokens() + REPLY_RESERVE_TOKENS - 1;

        let cut = cut_for(window, &history).expect("the history does not fit");

        // The oldest exchange goes first, and the cut lands on the
        // exchange that survives it.
        assert_eq!(cut.group_index, 1);
        assert_eq!(cut.messages.len(), 2);
    }

    #[test]
    fn a_text_delta_is_a_text_delta() {
        let item = MultiTurnStreamItem::StreamAssistantItem(Item::Event(StreamEvent::Text {
            part: Part::new(0),
            text: "Hello".to_owned(),
        }));

        assert_eq!(
            event_for(&item, None),
            Some(AgentEvent::TextDelta {
                text: "Hello".to_owned()
            })
        );
    }

    #[test]
    fn a_reasoning_delta_is_a_reasoning_delta() {
        let item = MultiTurnStreamItem::StreamAssistantItem(Item::Event(StreamEvent::Reasoning {
            part: Part::new(0),
            text: "thinking".to_owned(),
        }));

        assert_eq!(
            event_for(&item, None),
            Some(AgentEvent::ReasoningDelta {
                text: "thinking".to_owned()
            })
        );
    }

    #[test]
    fn a_tool_call_is_announced_and_then_reported_with_its_output() {
        let call = ToolCall::new(
            CallId::from_wire("call-1"),
            ToolFunction::new(ToolName::new("list_projects").unwrap(), json!({})),
        );
        let started = MultiTurnStreamItem::ToolCall {
            tool_call: call.clone(),
        };
        let finished = MultiTurnStreamItem::ToolResult {
            tool_result: ToolResult {
                call: call.id,
                name: call.function.name,
                content: vec![ToolResultContent::json(json!([]))],
                is_error: false,
            },
        };

        assert_eq!(
            event_for(&started, None),
            Some(AgentEvent::ToolCallStarted {
                call_id: "call-1".to_owned(),
                name: "list_projects".to_owned(),
            })
        );
        assert_eq!(
            event_for(&finished, None),
            Some(AgentEvent::ToolCallFinished {
                call_id: "call-1".to_owned(),
                name: "list_projects".to_owned(),
                output: "[]".to_owned(),
            })
        );
    }

    #[test]
    fn a_failing_tool_reports_its_own_message_to_the_model_and_to_the_caller() {
        // The framework's default mapping would replace the tool's own
        // message with a kind-level placeholder. The conversion does
        // not go through it, so the message the tool wrote is what the
        // model reads — and what the caller is told.
        let result = ToolResult {
            call: CallId::from_wire("call-1"),
            name: ToolName::new("find_project").unwrap(),
            content: vec![ToolResultContent::text("no project has the code AEGIS-1")],
            is_error: true,
        };
        let item = MultiTurnStreamItem::ToolResult {
            tool_result: result,
        };

        assert_eq!(
            event_for(&item, None),
            Some(AgentEvent::ToolCallFinished {
                call_id: "call-1".to_owned(),
                name: "find_project".to_owned(),
                output: "no project has the code AEGIS-1".to_owned(),
            })
        );
    }

    #[test]
    fn the_terminal_response_completes_the_turn_with_its_turn_id() {
        let item = MultiTurnStreamItem::FinalResponse(rig::agent::PromptResponse::new(
            "done",
            Default::default(),
        ));

        assert_eq!(
            event_for(&item, Some("turn-1")),
            Some(AgentEvent::Completed {
                turn_id: "turn-1".to_owned()
            })
        );
    }

    #[test]
    fn the_items_that_carry_no_event_carry_none() {
        let call = ToolCall::new(
            CallId::from_wire("call-1"),
            ToolFunction::new(ToolName::new("list_projects").unwrap(), json!({})),
        );

        assert_eq!(
            event_for(
                &MultiTurnStreamItem::ToolExecutionStarted { tool_call: call },
                None
            ),
            None
        );
    }

    #[test]
    fn a_parts_list_holds_the_reply_in_the_order_the_model_produced_it() {
        // The run's own transcript is the record: the assistant's
        // blocks and the results that answered them, in order. The
        // user's own message is not part of the reply and is left out.
        let mut response = rig::agent::PromptResponse::new("there are none", Default::default());
        response.messages = vec![
            Message::user("list the projects"),
            Message::Assistant(AssistantMessage::new(vec![
                AssistantContent::text("looking"),
                AssistantContent::ToolCall(ToolCall::new(
                    CallId::from_wire("call-1"),
                    ToolFunction::new(ToolName::new("list_projects").unwrap(), json!({})),
                )),
            ])),
            Message::tool_results(vec![ToolResult {
                call: CallId::from_wire("call-1"),
                name: ToolName::new("list_projects").unwrap(),
                content: vec![ToolResultContent::json(json!([]))],
                is_error: false,
            }]),
        ];

        let result = super::run_result(&response);

        assert_eq!(result.text, "there are none");
        assert_eq!(
            result.parts,
            vec![
                RunPart::Text {
                    text: "looking".to_owned(),
                },
                RunPart::ToolCall {
                    call_id: "call-1".to_owned(),
                    name: "list_projects".to_owned(),
                    arguments: json!({}),
                },
                RunPart::ToolResult {
                    call_id: "call-1".to_owned(),
                    name: "list_projects".to_owned(),
                    output: "[]".to_owned(),
                },
            ]
        );
    }
}
