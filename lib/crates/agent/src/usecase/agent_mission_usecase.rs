//! The agent mission usecase.
//!
//! An agent mission is the work the agent is set to do inside a
//! project. It belongs to the project rather than to a person, so
//! writing one — creating it, correcting it or withdrawing it —
//! requires the leader of that project. The rule lives here rather
//! than in the transport layer, so it is one unit-tested fact instead
//! of a line in a handler.
//!
//! Reading one is open: any authenticated caller may read an agent
//! mission. It is the project's work, and its existence is not a
//! secret.

use apis::agent::Actor;
use uuid::Uuid;

use std::collections::{HashMap, HashSet};

use crate::domain::{
    AgentMission, AgentMissionAttempt, AgentMissionAttemptRepository, AgentMissionKind,
    AgentMissionRepository, DomainError, NewAgentMission, NewAgentMissionAttempt,
    NewBatchedAgentMission, ProjectLookup,
};
use crate::usecase::commands::{
    BatchCreateAgentMissions, CreateAgentMission, CreateAgentMissionAttempt,
    UpdateAgentMissionSummary,
};
use crate::usecase::error::UsecaseError;
use crate::usecase::views::{AgentMissionAttemptView, AgentMissionView};

/// Async orchestration for the agent missions and the attempts made on
/// them.
pub struct AgentMissionUsecase<M, A, P> {
    missions: M,
    attempts: A,
    projects: P,
}

impl<M: AgentMissionRepository, A: AgentMissionAttemptRepository, P: ProjectLookup>
    AgentMissionUsecase<M, A, P>
{
    /// Build a new `AgentMissionUsecase` wrapping the supplied
    /// repositories.
    pub fn new(missions: M, attempts: A, projects: P) -> Self {
        Self {
            missions,
            attempts,
            projects,
        }
    }

    /// One agent mission by its id.
    pub async fn get(
        &self,
        _actor: &Actor,
        agent_mission_id: Uuid,
    ) -> Result<AgentMissionView, UsecaseError> {
        let agent_mission = self.missions.find_by_id(agent_mission_id).await?;
        Ok(AgentMissionView::from(agent_mission))
    }

    /// One agent mission by the three things that name it.
    ///
    /// The identifier is not the only handle on a piece of work: the
    /// project, the kind and the code name it too, and that is how the
    /// mission crate names its work as well.
    pub async fn get_by_natural_key(
        &self,
        _actor: &Actor,
        project_code: &str,
        mission_kind: AgentMissionKind,
        mission_code: &str,
    ) -> Result<AgentMissionView, UsecaseError> {
        let agent_mission = self
            .missions
            .find_by_natural_key(project_code, mission_kind, mission_code)
            .await?;
        Ok(AgentMissionView::from(agent_mission))
    }

    /// The agent missions of a project, optionally of one kind only.
    ///
    /// The order is the usecase's guarantee rather than the
    /// repository's: the same set is presented in the same sequence
    /// every time, whichever backend answers.
    pub async fn list(
        &self,
        _actor: &Actor,
        project_code: &str,
        mission_kind: Option<AgentMissionKind>,
    ) -> Result<Vec<AgentMissionView>, UsecaseError> {
        let mut agent_missions = self
            .missions
            .list_by_project(project_code, mission_kind)
            .await?;
        agent_missions.sort_by(|a, b| {
            (&a.project_code, a.mission_kind, &a.mission_code).cmp(&(
                &b.project_code,
                b.mission_kind,
                &b.mission_code,
            ))
        });
        Ok(agent_missions
            .into_iter()
            .map(AgentMissionView::from)
            .collect())
    }

    /// Add an agent mission: the work the agent is set to do.
    pub async fn create(
        &self,
        actor: &Actor,
        cmd: CreateAgentMission,
    ) -> Result<AgentMissionView, UsecaseError> {
        validate_create(&cmd)?;
        self.ensure_project_exists(&cmd.project_code).await?;
        self.ensure_leader(&cmd.project_code, &actor.user_code)
            .await?;

        let agent_mission = self
            .missions
            .create(NewAgentMission {
                id: Uuid::new_v4(),
                project_code: cmd.project_code,
                mission_kind: cmd.mission_kind,
                mission_code: cmd.mission_code,
                // The work has not been done yet, and the account of
                // it is written when it is.
                mission_summary: None,
                created_at: chrono::Utc::now(),
            })
            .await?;
        Ok(AgentMissionView::from(agent_mission))
    }

    /// The project the work belongs to must be there.
    async fn ensure_project_exists(&self, project_code: &str) -> Result<(), UsecaseError> {
        self.projects.get_by_code(project_code).await?;
        Ok(())
    }

    /// Create several agent missions that share one project and one
    /// kind, differing only in their mission code.
    ///
    /// The batch is atomic: either every code lands or none of them
    /// does. A code that is blank, or that appears twice in the batch,
    /// is refused before the repository is reached.
    pub async fn batch_create_agent_missions(
        &self,
        actor: &Actor,
        cmd: BatchCreateAgentMissions,
    ) -> Result<Vec<AgentMissionView>, UsecaseError> {
        // The input is refused before anything is asked of the project,
        // the way the single create refuses it: a blank project code
        // is a blank field, not a project that is not there.
        if cmd.project_code.trim().is_empty() {
            return Err(UsecaseError::Validation(DomainError::EmptyProjectCode));
        }

        if cmd.mission_codes.is_empty() {
            return Err(UsecaseError::Validation(DomainError::EmptyMissionBatch));
        }

        // The codes are checked against each other in one pass, so
        // that a long batch costs time proportional to its length
        // rather than to its square.
        let mut seen: HashSet<&str> = HashSet::with_capacity(cmd.mission_codes.len());
        for (index, code) in cmd.mission_codes.iter().enumerate() {
            if code.trim().is_empty() {
                return Err(UsecaseError::Validation(
                    DomainError::EmptyMissionCodeAtPosition(index),
                ));
            }
            if !seen.insert(code.as_str()) {
                return Err(UsecaseError::Validation(
                    DomainError::DuplicateAgentMission {
                        project_code: cmd.project_code.clone(),
                        mission_kind: cmd.mission_kind,
                        mission_code: code.clone(),
                    },
                ));
            }
        }

        // The whole batch was made at one moment, so they all carry
        // the same one.
        let created_at = chrono::Utc::now();
        let missions: Vec<NewBatchedAgentMission> = cmd
            .mission_codes
            .iter()
            .map(|code| NewBatchedAgentMission {
                id: Uuid::new_v4(),
                mission_code: code.clone(),
                created_at,
            })
            .collect();

        // The leadership is asked first, as the mission crate's batch
        // asks it, so that the two crates refuse in the same order.
        self.ensure_leader(&cmd.project_code, &actor.user_code)
            .await?;
        self.ensure_project_exists(&cmd.project_code).await?;

        let agent_missions = self
            .missions
            .bulk_create(&cmd.project_code, cmd.mission_kind, &missions)
            .await?;

        // The order the codes were asked for is the order the agent
        // missions come back in, so that the caller can match one to
        // the other. The port does not promise an order — the rows
        // come back in whatever order the backend answers in — so the
        // usecase imposes this one.
        let mut positions: HashMap<&str, usize> = HashMap::with_capacity(cmd.mission_codes.len());
        for (index, code) in cmd.mission_codes.iter().enumerate() {
            positions.entry(code.as_str()).or_insert(index);
        }
        let mut created: Vec<AgentMissionView> = agent_missions
            .into_iter()
            .map(AgentMissionView::from)
            .collect();
        created.sort_by_key(|view| {
            positions
                .get(view.mission_code.as_str())
                .copied()
                .unwrap_or(usize::MAX)
        });

        Ok(created)
    }

    /// Only a leader of the project may set the agent to work.
    async fn ensure_leader(&self, project_code: &str, user_code: &str) -> Result<(), UsecaseError> {
        if self.is_leader(project_code, user_code).await? {
            return Ok(());
        }
        Err(UsecaseError::Forbidden)
    }

    /// Whether the caller leads the project the work belongs to.
    async fn is_leader(&self, project_code: &str, user_code: &str) -> Result<bool, UsecaseError> {
        Ok(self.projects.is_leader(project_code, user_code).await?)
    }

    /// The owner of an attempt is the caller, or the application.
    ///
    /// An ordinary caller records an attempt under their own name and
    /// cannot take the application's: the reserved `system` word
    /// belongs to the application, and only a leader of the project
    /// the work belongs to may record work under it.
    ///
    /// The application is asked about first, so that a user whose own
    /// code were the reserved word could not slip past the rule by
    /// recording under their own name.
    async fn ensure_may_record_the_attempt(
        &self,
        actor: &Actor,
        agent_mission: &AgentMission,
        owner: &str,
    ) -> Result<(), UsecaseError> {
        if AgentMissionAttempt::is_system_owner(owner) {
            return self
                .ensure_leader(&agent_mission.project_code, &actor.user_code)
                .await;
        }
        if owner == actor.user_code {
            return Ok(());
        }
        Err(UsecaseError::Forbidden)
    }

    /// Write the agent's account of what it did onto the agent mission.
    ///
    /// A leader of the project may write it, and so may the owner of
    /// an attempt on it: the person who did the work is the person
    /// whose account of it is the mission's account of it.
    pub async fn update_summary(
        &self,
        actor: &Actor,
        cmd: UpdateAgentMissionSummary,
    ) -> Result<AgentMissionView, UsecaseError> {
        validate_summary(&cmd)?;
        let agent_mission = self.missions.find_by_id(cmd.agent_mission_id).await?;
        self.ensure_may_write_summary(actor, &agent_mission).await?;

        let agent_mission = self
            .missions
            .update_summary(cmd.agent_mission_id, cmd.mission_summary)
            .await?;
        Ok(AgentMissionView::from(agent_mission))
    }

    /// Withdraw the work: remove the agent mission and its attempts.
    ///
    /// Only a leader of the project may do it, and the removal obeys
    /// the same rule the create does.
    pub async fn delete(&self, actor: &Actor, agent_mission_id: Uuid) -> Result<(), UsecaseError> {
        let agent_mission = self.missions.find_by_id(agent_mission_id).await?;
        self.ensure_leader(&agent_mission.project_code, &actor.user_code)
            .await?;
        self.missions.delete(agent_mission_id).await?;
        Ok(())
    }

    /// The owner of an attempt on the work may write its summary, and
    /// so may a leader of the project.
    async fn ensure_may_write_summary(
        &self,
        actor: &Actor,
        agent_mission: &AgentMission,
    ) -> Result<(), UsecaseError> {
        if self
            .is_leader(&agent_mission.project_code, &actor.user_code)
            .await?
        {
            return Ok(());
        }
        let attempts = self.attempts.list_by_mission(agent_mission.id).await?;
        if attempts
            .iter()
            .any(|attempt| attempt.is_owned_by(&actor.user_code))
        {
            return Ok(());
        }
        Err(UsecaseError::Forbidden)
    }

    /// Record an attempt: the work that has been started.
    ///
    /// The attempt comes into existence when the work starts, so it
    /// always names the conversation the work happens in.
    ///
    /// The work must be there to be attempted, and the project it
    /// belongs to is what the authority is asked about.
    pub async fn create_attempt(
        &self,
        actor: &Actor,
        cmd: CreateAgentMissionAttempt,
    ) -> Result<AgentMissionAttemptView, UsecaseError> {
        validate_create_attempt(&cmd)?;

        // The work must be there to be attempted.
        let agent_mission = self.missions.find_by_id(cmd.agent_mission_id).await?;

        self.ensure_may_record_the_attempt(actor, &agent_mission, &cmd.owner)
            .await?;

        let attempt = self
            .attempts
            .create(NewAgentMissionAttempt {
                id: Uuid::new_v4(),
                agent_mission_id: agent_mission.id,
                owner: cmd.owner,
                custom_agent_code: cmd.custom_agent_code,
                conversation_id: cmd.conversation_id,
                created_at: chrono::Utc::now(),
            })
            .await?;
        Ok(AgentMissionAttemptView::from(attempt))
    }

    /// One attempt by its id.
    ///
    /// The attempt names a conversation, and a conversation's existence
    /// is not open: the attempt is for the owner who holds it, and for
    /// the leader of the project when the application owns it.
    pub async fn get_attempt(
        &self,
        actor: &Actor,
        attempt_id: Uuid,
    ) -> Result<AgentMissionAttemptView, UsecaseError> {
        let attempt = self.attempts.find_by_id(attempt_id).await?;
        self.ensure_may_see_attempt(actor, &attempt).await?;
        Ok(AgentMissionAttemptView::from(attempt))
    }

    /// The attempts made on one agent mission.
    ///
    /// A leader of the project sees their own attempts and the
    /// application's own — the work they set going. Anybody else sees
    /// only their own. A colleague's attempt is nobody else's
    /// business: the conversations of other people are not there to
    /// browse.
    pub async fn list_attempts(
        &self,
        actor: &Actor,
        agent_mission_id: Uuid,
    ) -> Result<Vec<AgentMissionAttemptView>, UsecaseError> {
        let agent_mission = self.missions.find_by_id(agent_mission_id).await?;
        let is_leader = self
            .is_leader(&agent_mission.project_code, &actor.user_code)
            .await?;
        let attempts = self.attempts.list_by_mission(agent_mission_id).await?;

        Ok(attempts
            .into_iter()
            .filter(|attempt| may_see_attempt(attempt, &actor.user_code, is_leader))
            .map(AgentMissionAttemptView::from)
            .collect())
    }

    /// Remove an attempt.
    ///
    /// The owner who holds it may remove it, and so may a leader of
    /// the project when the application owns it: a work that was
    /// started and abandoned leaves nothing behind.
    pub async fn delete_attempt(
        &self,
        actor: &Actor,
        attempt_id: Uuid,
    ) -> Result<(), UsecaseError> {
        let attempt = self.attempts.find_by_id(attempt_id).await?;
        self.ensure_may_see_attempt(actor, &attempt).await?;
        self.attempts.delete(attempt_id).await?;
        Ok(())
    }

    /// The owner of the attempt may see it and may remove it, and so
    /// may a leader of the project when the application owns it.
    async fn ensure_may_see_attempt(
        &self,
        actor: &Actor,
        attempt: &AgentMissionAttempt,
    ) -> Result<(), UsecaseError> {
        // The caller's own attempt is theirs, and the rule below says
        // so without being asked: the project is looked up only when
        // the answer is not already known.
        if attempt.is_owned_by(&actor.user_code) {
            return Ok(());
        }

        let agent_mission = self.missions.find_by_id(attempt.agent_mission_id).await?;
        let is_leader = self
            .is_leader(&agent_mission.project_code, &actor.user_code)
            .await?;

        if may_see_attempt(attempt, &actor.user_code, is_leader) {
            return Ok(());
        }
        Err(UsecaseError::Forbidden)
    }
}

/// Whether the caller may see the attempt, and may remove it.
///
/// The caller's own attempt is theirs. The application's own attempt
/// is the leader of the project's: it is the work the leader set
/// going, and there is nobody else it belongs to. A colleague's
/// attempt is nobody else's business — the conversations of other
/// people are not there to browse.
///
/// One rule, so that the listing, the single read and the remove
/// cannot disagree about the same attempt.
fn may_see_attempt(attempt: &AgentMissionAttempt, user_code: &str, is_leader: bool) -> bool {
    attempt.is_owned_by(user_code) || (is_leader && attempt.is_owned_by_the_application())
}

/// Reject empty / whitespace-only fields before any repository call.
fn validate_create_attempt(cmd: &CreateAgentMissionAttempt) -> Result<(), UsecaseError> {
    if cmd.owner.trim().is_empty() {
        return Err(UsecaseError::Validation(DomainError::EmptyOwner));
    }
    if cmd.custom_agent_code.trim().is_empty() {
        return Err(UsecaseError::Validation(DomainError::EmptyCode));
    }
    Ok(())
}

/// An empty summary is not a summary.
fn validate_summary(cmd: &UpdateAgentMissionSummary) -> Result<(), UsecaseError> {
    if cmd.mission_summary.trim().is_empty() {
        return Err(UsecaseError::Validation(DomainError::EmptyMissionSummary));
    }
    Ok(())
}

/// Reject empty / whitespace-only fields before any repository call.
fn validate_create(cmd: &CreateAgentMission) -> Result<(), UsecaseError> {
    if cmd.project_code.trim().is_empty() {
        return Err(UsecaseError::Validation(DomainError::EmptyProjectCode));
    }
    if cmd.mission_code.trim().is_empty() {
        return Err(UsecaseError::Validation(DomainError::EmptyMissionCode));
    }
    Ok(())
}
