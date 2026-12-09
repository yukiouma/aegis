use async_trait::async_trait;

use super::error::DomainError;
use super::mission_agent_note::MissionAgentNote;

/// Persistence-input DTO for [`MissionAgentNoteRepository::create`].
/// `mission_id` is a foreign key resolved at the usecase via
/// `MissionRepository::find_by_id` before the repo is called.
/// `invoker` is the user code of the person who called the agent; it
/// is written once at insert and never rewritten.
#[derive(Debug, Clone)]
pub struct MissionAgentNoteNew {
    pub mission_id: i64,
    pub invoker: String,
    pub content: String,
}

#[async_trait]
pub trait MissionAgentNoteRepository: Send + Sync {
    async fn create(&self, input: MissionAgentNoteNew) -> Result<MissionAgentNote, DomainError>;

    async fn find_by_id(&self, id: i64) -> Result<MissionAgentNote, DomainError>;

    /// The notes on a mission, oldest first. The rows come back in
    /// full; the *summary* the list operation projects them onto is
    /// a usecase concern, not a storage one.
    async fn list_by_mission(&self, mission_id: i64) -> Result<Vec<MissionAgentNote>, DomainError>;

    /// Replace the note's `content`. The `invoker` and the owning
    /// `mission_id` are left as they are.
    async fn update_content(
        &self,
        id: i64,
        content: String,
    ) -> Result<MissionAgentNote, DomainError>;

    /// Hard delete — the row is removed, not archived.
    async fn delete(&self, id: i64) -> Result<(), DomainError>;
}
