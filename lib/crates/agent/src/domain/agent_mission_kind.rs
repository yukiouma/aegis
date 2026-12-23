//! The kinds of work an agent mission covers.

use std::str::FromStr;

use super::error::DomainError;

/// The kind of work an agent mission covers.
///
/// Most of the kinds name a **subject area**: CRF, an SDTM
/// specification, an SDTM programming job, an ADaM specification, an
/// ADaM programming job or TFL. These are finer than the kinds a
/// *mission* covers. A mission covers CRF work, SDTM work, ADaM work
/// or TFL work; an agent mission says which of those families it is in
/// and, for SDTM and ADaM, which half of it — because writing a
/// specification and writing the programs that follow it are different
/// work, done from different prompts, and the agent is set to one of
/// them at a time.
///
/// So there is no plain "sdtm" agent mission: an SDTM agent mission is
/// either a specification or a programming job, and an ADaM agent
/// mission is likewise one or the other.
///
/// **Assignment** is the odd one out, and it is last for that reason.
/// It does not name a subject area: it names the work of editing who
/// is assigned to the missions of one kind in a project. It acts on
/// the subject areas rather than sitting beside them, so the kinds are
/// two things and not one list — a subject area, or the assignment of
/// the people on the missions of a subject area.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AgentMissionKind {
    Crf,
    SdtmSpec,
    SdtmProgramming,
    AdamSpec,
    AdamProgramming,
    Tfl,
    Assignment,
}

/// The refusal an assignment's code earns when it names no mission kind.
///
/// The kinds are named in the message, so the caller can fix the code
/// without looking them up elsewhere, and they are read from the one
/// list the domain holds — so the message and the list cannot drift
/// apart.
fn unknown_assignment_mission_kind(code: &str) -> DomainError {
    DomainError::UnknownAssignmentMissionKind(format!(
        "an assignment agent mission names one of the mission kinds ({}), not {code}",
        AgentMissionKind::ASSIGNMENT_MISSION_KINDS.join(", "),
    ))
}

impl AgentMissionKind {
    /// The mission kinds an assignment agent mission may name.
    ///
    /// An assignment agent mission's code names the kind of missions
    /// whose assignees it edits, and that kind is a **mission kind** —
    /// the mission crate's four — and not one of the subject areas
    /// above. The two vocabularies meet here and nowhere else: the
    /// subject areas are finer than the mission kinds, but the
    /// assignment names a mission kind whole.
    ///
    /// The agent crate cannot see the mission crate's kinds — no
    /// business crate depends on another — so it holds the list
    /// itself, and a test checks that the two agree. A new mission
    /// kind is a new name here too.
    pub const ASSIGNMENT_MISSION_KINDS: [&'static str; 4] = ["crf", "sdtm", "adam", "tfl"];

    /// The kind as it is written down: in the database column, and on
    /// the wire.
    pub const fn as_str(self) -> &'static str {
        match self {
            AgentMissionKind::Crf => "crf",
            AgentMissionKind::SdtmSpec => "sdtm_spec",
            AgentMissionKind::SdtmProgramming => "sdtm_programming",
            AgentMissionKind::AdamSpec => "adam_spec",
            AgentMissionKind::AdamProgramming => "adam_programming",
            AgentMissionKind::Tfl => "tfl",
            AgentMissionKind::Assignment => "assignment",
        }
    }

    /// Validate the code an agent mission of this kind carries.
    ///
    /// For the six subject areas the code is the work's own name, and
    /// the domain holds no list of them. For an assignment it names
    /// the kind of missions the assignment covers, and the domain does
    /// hold that list: a code that names no mission kind is refused
    /// before the work is recorded.
    pub fn validate_mission_code(self, mission_code: &str) -> Result<(), DomainError> {
        match self {
            AgentMissionKind::Assignment => {
                if Self::ASSIGNMENT_MISSION_KINDS.contains(&mission_code) {
                    Ok(())
                } else {
                    Err(unknown_assignment_mission_kind(mission_code))
                }
            }
            _ => Ok(()),
        }
    }
}

impl std::fmt::Display for AgentMissionKind {
    /// The kind as it is spelled on the wire, so that an error naming
    /// it names the thing a caller would type.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for AgentMissionKind {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "crf" => Ok(AgentMissionKind::Crf),
            "sdtm_spec" => Ok(AgentMissionKind::SdtmSpec),
            "sdtm_programming" => Ok(AgentMissionKind::SdtmProgramming),
            "adam_spec" => Ok(AgentMissionKind::AdamSpec),
            "adam_programming" => Ok(AgentMissionKind::AdamProgramming),
            "tfl" => Ok(AgentMissionKind::Tfl),
            "assignment" => Ok(AgentMissionKind::Assignment),
            other => Err(DomainError::UnknownAgentMissionKind(other.to_string())),
        }
    }
}

impl TryFrom<&str> for AgentMissionKind {
    type Error = DomainError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}
