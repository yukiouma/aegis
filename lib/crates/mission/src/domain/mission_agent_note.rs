use chrono::{DateTime, Utc};

use super::error::DomainError;

/// An agent's working note on a mission: what the agent did on the
/// mission, and why it decided to do it that way.
///
/// The note carries the **invoker** — the user who called the agent —
/// rather than the agent's own identity. The invoker is written once
/// at creation and is never rewritten; editing a note changes its
/// `content` only (see `MissionAgentNoteUsecase::update_agent_note`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissionAgentNote {
    pub id: i64,
    pub mission_id: i64,
    pub invoker: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl MissionAgentNote {
    /// Validating constructor used by tests and any in-crate path
    /// that builds from raw inputs. Empty `content` and empty
    /// `invoker` are rejected here.
    pub fn new(
        id: i64,
        mission_id: i64,
        invoker: String,
        content: String,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        if content.trim().is_empty() {
            return Err(DomainError::EmptyAgentNoteContent);
        }
        if invoker.trim().is_empty() {
            return Err(DomainError::EmptyAgentNoteInvoker);
        }
        Ok(Self {
            id,
            mission_id,
            invoker,
            content,
            created_at,
            updated_at,
        })
    }

    /// Bypasses validation. Reserved for the adapter row bridge.
    #[allow(dead_code)]
    pub(crate) fn for_repository(
        id: i64,
        mission_id: i64,
        invoker: String,
        content: String,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            mission_id,
            invoker,
            content,
            created_at,
            updated_at,
        }
    }
}
