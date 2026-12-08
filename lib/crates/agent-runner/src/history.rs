//! The provider's message list, and the builder that assembles it.
//!
//! The builder is the seam: a caller hands it text and never has to
//! build a provider message itself. It offers the preamble (the
//! conversation's instructions), the summary (which stands in for a
//! prefix of the branch), one user message, the assistant's text and
//! reasoning, a tool call and its matching tool result.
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
//! array. The preamble is therefore the history's *first message*,
//! and a runner that also gives the agent its own preamble must drop
//! that one again — otherwise the instructions travel twice.

use rig::memory::HeuristicTokenCounter;
use rig::message::{
    AssistantContent, AssistantMessage, CallId, Message, ToolCall, ToolFunction, ToolName,
    ToolResult, ToolResultContent,
};
use serde_json::Value;

/// What a history builder refuses.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum HistoryError {
    /// A tool's name was empty, which the provider rejects.
    #[error("a tool name cannot be empty")]
    EmptyToolName,
}

/// The builder of a [`ModelHistory`].
///
/// The builder is the seam between Aegis and the provider: a caller
/// hands it text, and never names a provider type. Its methods are
/// consuming, so a history reads as one chain.
#[derive(Debug, Default)]
pub struct HistoryBuilder {
    /// The conversation's instructions.
    preamble: Option<String>,
    /// The summary that stands in for a prefix of the branch.
    summary: Option<String>,
    /// The exchanges, in order.
    groups: Vec<Group>,
    /// The tool calls the builder has seen, with the id it gave each.
    calls: Vec<RecordedCall>,
}

/// One tool call, and the id the builder minted for it.
#[derive(Debug)]
struct RecordedCall {
    /// The id as the caller wrote it.
    id: String,
    /// The id the call carries.
    call_id: CallId,
}

/// One exchange: the user message that opened it, and what followed.
#[derive(Debug, Default)]
struct Group {
    /// The user message that opened the exchange.
    user: Option<Message>,
    /// The assistant's turns and the tool results, in order.
    segments: Vec<Segment>,
}

/// A run of one kind of content inside an exchange.
#[derive(Debug)]
enum Segment {
    /// The assistant's own blocks, folded into one message.
    Assistant(Vec<AssistantContent>),
    /// The tool's results, folded into one message.
    Results(Vec<ToolResult>),
}

impl HistoryBuilder {
    /// A builder with no preamble, no summary and no exchanges.
    pub fn new() -> Self {
        Self::default()
    }

    /// The conversation's instructions: the first system message.
    pub fn preamble(mut self, text: impl Into<String>) -> Self {
        self.preamble = Some(text.into());
        self
    }

    /// The summary that stands in for a prefix of the branch: the second
    /// leading system message, beside the preamble.
    pub fn summary(mut self, text: impl Into<String>) -> Self {
        self.summary = Some(text.into());
        self
    }

    /// One user message, and the exchange it opens.
    pub fn user(mut self, text: impl Into<String>) -> Self {
        self.groups.push(Group {
            user: Some(Message::user(text)),
            segments: Vec::new(),
        });
        self
    }

    /// The assistant's text, added to the current exchange.
    pub fn assistant_text(mut self, text: impl Into<String>) -> Self {
        self.assistant(AssistantContent::text(text));
        self
    }

    /// The assistant's reasoning, added to the current exchange.
    pub fn assistant_reasoning(mut self, text: impl Into<String>) -> Self {
        self.assistant(AssistantContent::reasoning(text));
        self
    }

    /// A tool the assistant called, added to the current exchange.
    ///
    /// The call's id is the provider's own, so that the result that
    /// answers it pairs with it.
    pub fn assistant_tool_call(
        mut self,
        call_id: impl Into<String>,
        name: impl Into<String>,
        arguments: Value,
    ) -> Result<Self, HistoryError> {
        let name = ToolName::new(name.into()).map_err(|_| HistoryError::EmptyToolName)?;
        let id = call_id.into();
        let call = CallId::from_wire(&id);
        self.calls.push(RecordedCall {
            id,
            call_id: call.clone(),
        });
        self.assistant(AssistantContent::ToolCall(ToolCall::new(
            call,
            ToolFunction::new(name, arguments),
        )));
        Ok(self)
    }

    /// The result of a called tool, added to the current exchange.
    ///
    /// The result carries the id of the call it answers, so the pair
    /// survives the round trip to the provider.
    pub fn tool_result(
        mut self,
        call_id: impl Into<String>,
        name: impl Into<String>,
        output: impl Into<String>,
    ) -> Result<Self, HistoryError> {
        let name = ToolName::new(name.into()).map_err(|_| HistoryError::EmptyToolName)?;
        let id = call_id.into();
        let call = self.call_id_for(&id);
        let result = ToolResult {
            call,
            name,
            content: vec![ToolResultContent::text(output.into())],
            is_error: false,
        };
        let group = self.current_group_mut();
        match group.segments.last_mut() {
            Some(Segment::Results(results)) => results.push(result),
            _ => group.segments.push(Segment::Results(vec![result])),
        }
        Ok(self)
    }

    /// The finished message list.
    pub fn build(self) -> ModelHistory {
        let mut messages = Vec::new();
        // The preamble and the summary lead the history, and the
        // provider's wire collects the run of leading system messages
        // into its `system` array. An empty one is left out: the
        // provider drops an empty system message anyway.
        if let Some(preamble) = self.preamble.filter(|text| !text.is_empty()) {
            messages.push(Message::system(preamble));
        }
        if let Some(summary) = self.summary.filter(|text| !text.is_empty()) {
            messages.push(Message::system(summary));
        }
        let leading = messages.len();

        let mut group_lengths = Vec::with_capacity(self.groups.len());
        for group in &self.groups {
            let group_messages = group.messages();
            group_lengths.push(group_messages.len());
            messages.extend(group_messages);
        }

        ModelHistory {
            messages,
            group_lengths,
            leading,
        }
    }

    /// The assistant's own block, added to the current exchange.
    fn assistant(&mut self, content: AssistantContent) {
        let group = self.current_group_mut();
        match group.segments.last_mut() {
            Some(Segment::Assistant(blocks)) => blocks.push(content),
            _ => group.segments.push(Segment::Assistant(vec![content])),
        }
    }

    /// The exchange being filled, opened when the history has none.
    fn current_group_mut(&mut self) -> &mut Group {
        if self.groups.is_empty() {
            self.groups.push(Group::default());
        }
        let index = self.groups.len() - 1;
        &mut self.groups[index]
    }

    /// The id a tool's result answers: the call's own id when the
    /// builder has seen that call, so that the pair the provider
    /// matches is the pair that was built.
    fn call_id_for(&self, id: &str) -> CallId {
        self.calls
            .iter()
            .rev()
            .find(|call| call.id == id)
            .map(|call| call.call_id.clone())
            .unwrap_or_else(|| CallId::from_wire(id))
    }
}

impl Group {
    /// The exchange's messages, in the order the provider reads them.
    fn messages(&self) -> Vec<Message> {
        let mut messages = Vec::with_capacity(1 + self.segments.len());
        if let Some(user) = &self.user {
            messages.push(user.clone());
        }
        for segment in &self.segments {
            let message = match segment {
                Segment::Assistant(blocks) => {
                    Message::Assistant(AssistantMessage::new(blocks.clone()))
                }
                Segment::Results(results) => Message::tool_results(results.clone()),
            };
            messages.push(message);
        }
        messages
    }
}

/// The provider's message list, and what it costs.
///
/// The list is the conversation's preamble, then the summary that
/// stands in for a prefix of the branch, then the exchanges.
#[derive(Debug, Clone)]
pub struct ModelHistory {
    /// The message list, in the order the provider reads it.
    messages: Vec<Message>,
    /// How many messages each exchange holds, in order.
    group_lengths: Vec<usize>,
    /// How many leading system messages the list carries.
    leading: usize,
}

impl ModelHistory {
    /// The message list, in the order the provider reads it.
    ///
    /// This is the provider's own list: the runner hands it to the
    /// provider as it is. It stays inside the crate — a caller outside
    /// it never names a provider type.
    pub(crate) fn messages(&self) -> &[Message] {
        &self.messages
    }

    /// About how many tokens the messages cost.
    ///
    /// The estimate is rig's heuristic counter: four bytes per token
    /// and four tokens of overhead per message. It is an estimate, not
    /// a count.
    pub fn estimate_tokens(&self) -> u64 {
        let counter = HeuristicTokenCounter::default();
        self.messages
            .iter()
            .map(|message| counter.count(message) as u64)
            .sum()
    }

    /// How many exchanges the history holds.
    pub fn groups(&self) -> usize {
        self.group_lengths.len()
    }

    /// The prefix that has to go for the rest to fit `budget`, and where
    /// the cut lands.
    ///
    /// `None` when the history already fits, and when it holds no
    /// exchange to drop. The oldest exchanges go first, and the preamble
    /// and the summary never go: they are the conversation's instructions
    /// and the account of what came before, and the summary replaces
    /// what the cut removes.
    ///
    /// The **newest exchange never goes either**: it is the user's own
    /// question, and a branch that does not fit is lossy rather than
    /// failed — a cut that took the question with it would leave the run
    /// with nothing to answer.
    pub fn cut(&self, budget: u64) -> Option<Cut> {
        if self.group_lengths.is_empty() {
            return None;
        }
        let counter = HeuristicTokenCounter::default();
        let cost = |messages: &[Message]| -> u64 {
            messages
                .iter()
                .map(|message| counter.count(message) as u64)
                .sum()
        };

        let fixed = cost(&self.messages[..self.leading]);
        let group_messages = self.group_messages();
        let group_costs: Vec<u64> = group_messages
            .iter()
            .map(|messages| cost(messages))
            .collect();
        let total: u64 = group_costs.iter().sum();
        if fixed + total <= budget {
            return None;
        }

        // The newest exchange is the user's own question, so it is the
        // one exchange the cut may not take.
        let droppable = group_costs.len() - 1;
        if droppable == 0 {
            return None;
        }

        // The oldest exchanges go first: drop them until the rest fits.
        let mut dropped_cost = 0u64;
        let mut dropped = 0usize;
        for (index, group_cost) in group_costs.iter().take(droppable).enumerate() {
            dropped_cost += group_cost;
            if fixed + (total - dropped_cost) <= budget {
                dropped = index + 1;
                break;
            }
        }
        // Nothing fits even with every older exchange gone: the cut
        // takes them all but the newest, so the run still has a
        // question to answer. The request may still overflow the window
        // — a branch that does not fit is lossy, not failed.
        if dropped == 0 {
            dropped = droppable;
        }

        let messages: Vec<Message> = group_messages[..dropped].concat();
        Some(Cut {
            group_index: dropped,
            messages,
        })
    }

    /// The exchanges' messages, in order.
    fn group_messages(&self) -> Vec<Vec<Message>> {
        let mut groups = Vec::with_capacity(self.group_lengths.len());
        let mut offset = self.leading;
        for length in &self.group_lengths {
            groups.push(self.messages[offset..offset + length].to_vec());
            offset += length;
        }
        groups
    }
}

/// The prefix of a history that has to go, and where the cut lands.
#[derive(Debug, Clone)]
pub struct Cut {
    /// The index of the first exchange that survives the cut.
    ///
    /// The dropped prefix is the exchanges `0..group_index`, so the
    /// exchange before it is the one the cut covers through.
    pub group_index: usize,
    /// The messages of the dropped prefix, in order.
    ///
    /// The provider's own messages, so they stay inside the crate — a
    /// caller outside it never names a provider type.
    pub(crate) messages: Vec<Message>,
}

#[cfg(test)]
mod tests {
    use rig::completion::CompletionRequest;
    use rig::message::{AssistantContent, Message, UserContent};
    use rig::providers::anthropic::AnthropicConfig;
    use rig::wire::{Body, Mode, Wire};
    use serde_json::json;

    use super::{HistoryBuilder, HistoryError};

    /// The text of a message, for the assertions that read one.
    fn text_of(message: &Message) -> &str {
        match message {
            Message::System { content } => content,
            Message::User { content } => match &content[0] {
                UserContent::Text(text) => &text.text,
                other => panic!("expected a text block, got {other:?}"),
            },
            Message::Assistant(turn) => match &turn.content[0] {
                AssistantContent::Text(text) => &text.text,
                other => panic!("expected a text block, got {other:?}"),
            },
        }
    }

    #[test]
    fn the_preamble_and_the_summary_lead_the_history() {
        let history = HistoryBuilder::new()
            .preamble("instructions")
            .summary("what happened before")
            .user("hello")
            .assistant_text("hi")
            .build();

        let messages = history.messages();
        assert_eq!(messages.len(), 4);
        assert_eq!(text_of(&messages[0]), "instructions");
        assert_eq!(text_of(&messages[1]), "what happened before");
        assert_eq!(text_of(&messages[2]), "hello");
        assert_eq!(text_of(&messages[3]), "hi");
    }

    #[test]
    fn the_summary_rides_with_the_preamble_in_the_providers_system_array() {
        // The Anthropic wire collects the *run of leading* system messages
        // into the request's `system` array, one text block each. The
        // summary is the second leading system message, so it lands beside
        // the preamble rather than among the messages.
        let history = HistoryBuilder::new()
            .preamble("instructions")
            .summary("what happened before")
            .user("hello")
            .build();

        let mut request = CompletionRequest::new(Message::user("hello"));
        request.max_tokens = Some(1024);
        request.chat_history = history
            .messages()
            .iter()
            .cloned()
            .map(std::sync::Arc::new)
            .collect();

        let encoded = AnthropicConfig::new("key")
            .completion("model")
            .encode(request, Mode::Unary)
            .expect("the request encodes");
        let body = match encoded.request.body() {
            Body::Bytes(bytes) => {
                serde_json::from_slice::<serde_json::Value>(bytes).expect("the body is json")
            }
            Body::Multipart(_) => panic!("the request body is not a form"),
        };

        assert_eq!(
            body["system"],
            json!([
                {"type": "text", "text": "instructions"},
                {"type": "text", "text": "what happened before"},
            ])
        );
    }

    #[test]
    fn an_exchange_is_the_user_message_and_what_follows_it() {
        let history = HistoryBuilder::new()
            .user("list the projects")
            .assistant_text("looking")
            .assistant_tool_call("call-1", "list_projects", json!({}))
            .unwrap()
            .tool_result("call-1", "list_projects", "[]")
            .unwrap()
            .assistant_text("there are none")
            .build();

        assert_eq!(history.groups(), 1);
        let messages = history.messages();
        assert_eq!(messages.len(), 4);
        assert_eq!(text_of(&messages[0]), "list the projects");
        assert_eq!(text_of(&messages[1]), "looking");
        assert_eq!(text_of(&messages[3]), "there are none");
    }

    #[test]
    fn a_tool_call_and_its_result_carry_the_same_id() {
        let history = HistoryBuilder::new()
            .user("list the projects")
            .assistant_tool_call("call-1", "list_projects", json!({}))
            .unwrap()
            .tool_result("call-1", "list_projects", "[]")
            .unwrap()
            .build();

        let messages = history.messages();
        let Message::Assistant(turn) = &messages[1] else {
            panic!("the tool call is the assistant's second message");
        };
        let AssistantContent::ToolCall(call) = &turn.content[0] else {
            panic!("the assistant called a tool");
        };
        let Message::User { content } = &messages[2] else {
            panic!("the tool result is a user message");
        };
        let UserContent::ToolResult(result) = &content[0] else {
            panic!("the user message carries the tool's result");
        };

        assert_eq!(call.id, result.call);
        assert_eq!(call.id.to_string(), "call-1");
        assert_eq!(result.name.as_str(), "list_projects");
    }

    #[test]
    fn the_token_estimate_counts_every_message() {
        // rig's heuristic counter: four bytes per token, four tokens of
        // overhead per message. Eight bytes of text are two tokens.
        let history = HistoryBuilder::new().user("12345678").build();
        assert_eq!(history.estimate_tokens(), 2 + 4);

        let history = HistoryBuilder::new()
            .preamble("12345678")
            .summary("12345678")
            .user("12345678")
            .build();
        assert_eq!(history.estimate_tokens(), 3 * (2 + 4));
    }

    #[test]
    fn the_history_counts_its_exchanges() {
        let history = HistoryBuilder::new()
            .user("one")
            .assistant_text("first")
            .user("two")
            .assistant_text("second")
            .build();

        assert_eq!(history.groups(), 2);
    }

    #[test]
    fn a_history_that_fits_needs_no_cut() {
        let history = HistoryBuilder::new()
            .user("one")
            .assistant_text("first")
            .build();

        assert!(history.cut(1_000).is_none());
    }

    #[test]
    fn the_cut_names_the_prefix_that_has_to_go() {
        let history = HistoryBuilder::new()
            .user("one")
            .assistant_text("first")
            .user("two")
            .assistant_text("second")
            .build();

        // One exchange of two messages of four bytes each costs twelve
        // tokens, so a budget of twenty fits one exchange and not two.
        let cut = history.cut(20).expect("the history does not fit");

        assert_eq!(cut.group_index, 1);
        assert_eq!(cut.messages.len(), 2);
        assert_eq!(text_of(&cut.messages[0]), "one");
        assert_eq!(text_of(&cut.messages[1]), "first");
    }

    #[test]
    fn a_tool_the_provider_would_reject_is_reported() {
        let error = HistoryBuilder::new()
            .user("hello")
            .assistant_tool_call("call-1", "", json!({}))
            .expect_err("an empty tool name is refused");

        assert_eq!(error, HistoryError::EmptyToolName);
    }
}
