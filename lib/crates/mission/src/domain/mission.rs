use chrono::{DateTime, Utc};

use super::assignee::Assignee;
use super::error::DomainError;
use super::mission_kind::MissionKind;

/// True when a mission description is present but says nothing.
///
/// A blank description is refused rather than stored: it would be
/// indistinguishable from no description at all. The domain, the
/// usecase and the database all refuse one, so the rule lives here
/// once.
pub fn mission_description_is_blank(description: &Option<String>) -> bool {
    description.as_ref().is_some_and(|d| d.trim().is_empty())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mission {
    pub id: i64,
    pub project_code: String,
    pub mission_kind: MissionKind,
    pub mission_code: String,
    /// Free text saying what the mission is for. Absent when there is
    /// nothing to say.
    pub mission_description: Option<String>,
    pub assignees: Vec<Assignee>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Mission {
    /// Validating constructor used by tests and any in-crate path
    /// that builds from raw inputs. The assignee list is not
    /// validated here — uniqueness of `(user_code, role)` within
    /// a mission is the usecase's job.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: i64,
        project_code: String,
        mission_kind: MissionKind,
        mission_code: String,
        mission_description: Option<String>,
        assignees: Vec<Assignee>,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        if mission_code.trim().is_empty() {
            return Err(DomainError::EmptyMissionCode);
        }
        if mission_description_is_blank(&mission_description) {
            return Err(DomainError::EmptyMissionDescription);
        }
        Ok(Self {
            id,
            project_code,
            mission_kind,
            mission_code,
            mission_description,
            assignees,
            created_at,
            updated_at,
        })
    }

    /// Bypasses validation. Reserved for the adapter row bridge.
    #[allow(dead_code, clippy::too_many_arguments)]
    pub(crate) fn for_repository(
        id: i64,
        project_code: String,
        mission_kind: MissionKind,
        mission_code: String,
        mission_description: Option<String>,
        assignees: Vec<Assignee>,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            project_code,
            mission_kind,
            mission_code,
            mission_description,
            assignees,
            created_at,
            updated_at,
        }
    }
}
