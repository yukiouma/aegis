use crate::domain::{MissionKind, MissionRole};

#[derive(Debug, Clone)]
pub struct CreateMission {
    pub project_code: String,
    pub mission_kind: MissionKind,
    pub mission_code: String,
    /// Free text saying what the mission is for. Absent when there is
    /// nothing to say.
    pub mission_description: Option<String>,
    pub assignees: Vec<AssigneeData>,
}

#[derive(Debug, Clone)]
pub struct AssigneeData {
    pub user_code: String,
    pub role: MissionRole,
}

/// One mission in a batch — the code that names it and the
/// description it carries. The description is optional: a mission in
/// a batch may have nothing to say.
#[derive(Debug, Clone)]
pub struct BatchMissionData {
    pub mission_code: String,
    pub mission_description: Option<String>,
}

/// Input to `MissionUsecase::batch_create_missions`. Every mission
/// in the batch shares one project and one kind, and differs in its
/// code and its description. A batch-created mission carries no
/// assignee.
#[derive(Debug, Clone)]
pub struct BatchCreateMissions {
    pub project_code: String,
    pub mission_kind: MissionKind,
    pub missions: Vec<BatchMissionData>,
}

/// Input to `MissionIssueUsecase::create_issue`. The
/// `description` is the only mutable text field after creation;
/// `target_item` is caller-supplied at creation and immutable
/// afterwards.
#[derive(Debug, Clone)]
pub struct CreateIssue {
    pub mission_id: i64,
    pub target_item: Option<String>,
    pub description: String,
}
