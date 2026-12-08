//! The agent's view of a conversation.
//!
//! The view is what the model is shown: the summary that stands in for
//! a prefix of the branch, and the branch's turns after the cut.
//!
//! **The cut is the desktop's decision.** The server owns the tree,
//! the branch and the summaries valid for it; *which* of those
//! summaries stands in for *which* prefix of the branch is the
//! requirement's design put on the caller, and the caller here is the
//! desktop. The rule lives in this module:
//!
//! 1. the **deepest** valid summary stands in for the branch's prefix
//!    — the last of the summaries the server sent, which it sorted
//!    shallowest cut first;
//! 2. the branch is cut at the turn that summary covers through — with
//!    no summary, the cut is the beginning of the branch;
//! 3. only the turns after the cut are shown.
//!
//! The system turn is never one of them: it is the conversation's
//! instructions, and instructions are not a message.

use uuid::Uuid;

use crate::http::agent::conversation::{ConversationViewResponse, TurnRole, TurnViewResponse};

/// The summary that stands in for a prefix of the branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchSummary {
    /// The turn the summary covers through.
    ///
    /// The cut lands immediately after this turn: it is the last turn
    /// the summary stands in for.
    pub upto_turn_id: Uuid,
    /// The summary's text.
    pub text: String,
}

/// One exchange of the branch: the user's turn and the reply that
/// answered it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exchange {
    /// The user's turn — the exchange opens with it.
    pub user_turn_id: Uuid,
    /// The agent's reply, when the branch has one.
    pub reply_turn_id: Option<Uuid>,
}

impl Exchange {
    /// The turn the exchange covers through — its last turn.
    ///
    /// A summary that covers the exchange is keyed by this turn: the
    /// cut lands immediately after it.
    pub fn end(&self) -> Uuid {
        self.reply_turn_id.unwrap_or(self.user_turn_id)
    }
}

/// The agent's view of a conversation.
///
/// The view holds the branch's turns **after** the cut. The summary
/// that stands in for the prefix is carried beside them, so a caller
/// that writes a summary of its own can move the cut with
/// [`AgentView::with_summary`].
#[derive(Debug, Clone)]
pub struct AgentView {
    /// The summary that stands in for the branch's prefix.
    pub summary: Option<BranchSummary>,
    /// The branch's turns, root to leaf, without the system turn.
    pub branch: Vec<TurnViewResponse>,
    /// The index in [`AgentView::branch`] of the first turn the model
    /// is shown.
    pub cut: usize,
}

impl AgentView {
    /// The agent's view of a conversation.
    ///
    /// The deepest summary the server sent stands in for the branch's
    /// prefix, and the branch is cut at the turn that summary covers
    /// through. With no summary the cut is the beginning of the
    /// branch.
    pub fn of(conversation: &ConversationViewResponse) -> Self {
        let branch = branch_of(conversation);
        let summary = deepest_summary(conversation, &branch);
        let cut = summary
            .as_ref()
            .and_then(|summary| {
                branch
                    .iter()
                    .position(|turn| turn.id == summary.upto_turn_id)
            })
            .map(|index| index + 1)
            .unwrap_or(0);
        Self {
            summary,
            branch,
            cut,
        }
    }

    /// The branch's turns after the cut — the ones the model is shown.
    pub fn turns(&self) -> &[TurnViewResponse] {
        &self.branch[self.cut..]
    }

    /// The exchanges the view holds, in order.
    ///
    /// Each exchange is a user's turn and the reply that answered it.
    /// The turn the model is answering — the newest user turn — has no
    /// reply yet and is an exchange of its own.
    ///
    /// The exchanges are the runner's groups: one user message each,
    /// with the assistant's blocks and the tool results that followed
    /// it. The runner's cut names an exchange by its index, so the
    /// index is what the desktop turns into a turn id.
    pub fn exchanges(&self) -> Vec<Exchange> {
        let mut exchanges: Vec<Exchange> = Vec::new();
        for turn in self.turns() {
            match turn.role {
                TurnRole::User => exchanges.push(Exchange {
                    user_turn_id: turn.id,
                    reply_turn_id: None,
                }),
                TurnRole::Agent => match exchanges.last_mut() {
                    Some(exchange) if exchange.reply_turn_id.is_none() => {
                        exchange.reply_turn_id = Some(turn.id);
                    }
                    _ => exchanges.push(Exchange {
                        user_turn_id: turn.id,
                        reply_turn_id: Some(turn.id),
                    }),
                },
                TurnRole::System => {}
            }
        }
        exchanges
    }

    /// The turn the exchange at `index` covers through.
    ///
    /// The runner's cut lands at the first exchange that survives it,
    /// so the exchange the summary covers through is the one before it
    /// — and the summary is keyed by that exchange's last turn.
    pub fn exchange_end(&self, index: usize) -> Option<Uuid> {
        self.exchanges().get(index).map(Exchange::end)
    }

    /// The view of the same conversation with the summary the desktop
    /// has just written standing in for the prefix.
    ///
    /// The cut moves to the turn the new summary covers through, so
    /// the turns it stands in for are the ones the model no longer
    /// sees. A summary whose turn is not on the branch leaves the cut
    /// where it was.
    pub fn with_summary(&self, summary: BranchSummary) -> Self {
        let cut = self
            .branch
            .iter()
            .position(|turn| turn.id == summary.upto_turn_id)
            .map(|index| index + 1)
            .unwrap_or(self.cut);
        Self {
            summary: Some(summary),
            branch: self.branch.clone(),
            cut,
        }
    }
}

/// The branch's turns, root to leaf, without the system turn.
///
/// The system turn is the conversation's instructions, and instructions
/// are never replayed as a message — so it is not one of the turns the
/// model is shown.
fn branch_of(conversation: &ConversationViewResponse) -> Vec<TurnViewResponse> {
    conversation
        .active_path
        .iter()
        .filter_map(|id| conversation.turns.iter().find(|turn| turn.id == *id))
        .filter(|turn| turn.role != TurnRole::System)
        .cloned()
        .collect()
}

/// The deepest summary that stands for a prefix of the branch.
///
/// The server sends the summaries valid for the branch, sorted
/// shallowest cut first, so the last one is the deepest. A summary
/// whose turn is not on the branch cannot have its cut placed, so it
/// is not a summary the view can stand in front of — and the next
/// deepest one is taken instead.
fn deepest_summary(
    conversation: &ConversationViewResponse,
    branch: &[TurnViewResponse],
) -> Option<BranchSummary> {
    conversation
        .summaries
        .iter()
        .rev()
        .find(|summary| branch.iter().any(|turn| turn.id == summary.upto_turn_id))
        .map(|summary| BranchSummary {
            upto_turn_id: summary.upto_turn_id,
            text: summary.text.clone(),
        })
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};

    use super::*;
    use crate::http::agent::conversation::{
        PartKind, PartViewResponse, SummaryViewResponse, TurnRole, TurnViewResponse,
    };

    const CONVERSATION: &str = "6f0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11";
    const SYSTEM: &str = "11111111-1111-4111-8111-111111111111";
    const USER_1: &str = "22222222-2222-4222-8222-222222222222";
    const AGENT_1: &str = "33333333-3333-4333-8333-333333333333";
    const USER_2: &str = "44444444-4444-4444-8444-444444444444";

    /// An id the server would hand out.
    fn uuid(value: &str) -> Uuid {
        Uuid::parse_str(value).expect("the id parses")
    }

    /// A turn holding one text part.
    fn turn(id: &str, role: TurnRole, text: &str) -> TurnViewResponse {
        TurnViewResponse {
            id: uuid(id),
            parent_turn_id: None,
            role,
            created_at: Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap(),
            parts: vec![PartViewResponse {
                id: Uuid::nil(),
                ordinal: 0,
                kind: PartKind::Text,
                text: Some(text.to_owned()),
                data: None,
            }],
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

    /// A conversation: the system turn that roots the tree, then a
    /// user's turn, the reply that answered it, and another question.
    fn conversation() -> ConversationViewResponse {
        ConversationViewResponse {
            id: uuid(CONVERSATION),
            owner_code: "u1".to_owned(),
            title: "New conversation".to_owned(),
            current_leaf_turn_id: Some(uuid(USER_2)),
            created_at: Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 1, 2, 0, 0, 0).unwrap(),
            turns: vec![
                turn(SYSTEM, TurnRole::System, "Be brief."),
                turn(USER_1, TurnRole::User, "what studies exist?"),
                turn(AGENT_1, TurnRole::Agent, "two studies."),
                turn(USER_2, TurnRole::User, "and their missions?"),
            ],
            active_path: vec![uuid(SYSTEM), uuid(USER_1), uuid(AGENT_1), uuid(USER_2)],
            summaries: Vec::new(),
        }
    }

    #[test]
    fn without_a_summary_the_whole_branch_is_shown() {
        let view = AgentView::of(&conversation());

        assert_eq!(view.summary, None);
        assert_eq!(view.cut, 0);
        assert_eq!(
            view.turns().iter().map(|turn| turn.id).collect::<Vec<_>>(),
            vec![uuid(USER_1), uuid(AGENT_1), uuid(USER_2)]
        );
    }

    #[test]
    fn the_system_turn_is_never_one_of_the_turns_the_model_is_shown() {
        let view = AgentView::of(&conversation());

        assert!(
            view.turns()
                .iter()
                .all(|turn| turn.role != TurnRole::System),
            "the system turn is the instructions, not a message"
        );
    }

    #[test]
    fn the_deepest_summary_stands_in_for_the_prefix() {
        let mut conversation = conversation();
        conversation.summaries = vec![
            summary(USER_1, "the first question"),
            summary(AGENT_1, "what was asked and answered"),
        ];

        let view = AgentView::of(&conversation);

        // The last summary is the deepest one: it stands in for the
        // branch through the reply, and only the question after it is
        // shown.
        assert_eq!(
            view.summary,
            Some(BranchSummary {
                upto_turn_id: uuid(AGENT_1),
                text: "what was asked and answered".to_owned(),
            })
        );
        assert_eq!(
            view.turns().iter().map(|turn| turn.id).collect::<Vec<_>>(),
            vec![uuid(USER_2)]
        );
    }

    #[test]
    fn a_summary_the_branch_does_not_hold_cannot_have_its_cut_placed() {
        let mut conversation = conversation();
        conversation.summaries = vec![summary(
            "99999999-9999-4999-8999-999999999999",
            "a summary of another branch",
        )];

        let view = AgentView::of(&conversation);

        assert_eq!(view.summary, None);
        assert_eq!(view.cut, 0);
    }

    #[test]
    fn the_exchanges_are_the_users_turn_and_the_reply_that_answered_it() {
        let view = AgentView::of(&conversation());

        assert_eq!(
            view.exchanges(),
            vec![
                Exchange {
                    user_turn_id: uuid(USER_1),
                    reply_turn_id: Some(uuid(AGENT_1)),
                },
                Exchange {
                    user_turn_id: uuid(USER_2),
                    reply_turn_id: None,
                },
            ]
        );
    }

    #[test]
    fn an_exchange_covers_through_its_last_turn() {
        let view = AgentView::of(&conversation());

        // The runner's cut lands at the first exchange that survives
        // it, so the summary is keyed by the exchange before it.
        assert_eq!(view.exchange_end(0), Some(uuid(AGENT_1)));
        assert_eq!(view.exchange_end(1), Some(uuid(USER_2)));
        assert_eq!(view.exchange_end(2), None);
    }

    #[test]
    fn a_summary_the_desktop_wrote_moves_the_cut() {
        let view = AgentView::of(&conversation());

        let view = view.with_summary(BranchSummary {
            upto_turn_id: uuid(AGENT_1),
            text: "what was asked and answered".to_owned(),
        });

        assert_eq!(view.cut, 2);
        assert_eq!(
            view.turns().iter().map(|turn| turn.id).collect::<Vec<_>>(),
            vec![uuid(USER_2)]
        );
        assert_eq!(
            view.summary.map(|summary| summary.text),
            Some("what was asked and answered".to_owned())
        );
    }
}
