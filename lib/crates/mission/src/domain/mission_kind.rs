use std::str::FromStr;

use super::error::DomainError;

/// The kind of work a **mission** covers.
///
/// A mission is the assignment of people to work, and it is scoped to
/// one kind of work and one piece of that work.
///
/// Writing a specification and writing the programs that follow it are
/// different work, and the people on them are different people, so SDTM
/// and ADaM each split into a specification and a programming job.
/// There is no plain "sdtm" mission and no plain "adam" mission: a
/// mission always says which half of the work it stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MissionKind {
    Crf,
    SdtmSpec,
    SdtmProgramming,
    AdamSpec,
    AdamProgramming,
    Tfl,
}

impl MissionKind {
    /// Every kind, in the order the kinds are listed in.
    ///
    /// The kinds are named in more than one place in this file — the
    /// enum names them, this list holds them, and the spelling of
    /// each is written out twice more. This list is what the test
    /// that pins the kinds reads, and what the schema's check is
    /// compared against: the kinds the domain knows and the kinds the
    /// database allows are one set because a test says so, not
    /// because this list says so.
    ///
    /// A kind added to the enum goes here too. Rust cannot ask an
    /// enum how many variants it has, so nothing but this list joins
    /// the two — and a kind that is in the enum and not here is a kind
    /// the schema does not know about.
    pub const ALL: &'static [Self] = &[
        Self::Crf,
        Self::SdtmSpec,
        Self::SdtmProgramming,
        Self::AdamSpec,
        Self::AdamProgramming,
        Self::Tfl,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            MissionKind::Crf => "crf",
            MissionKind::SdtmSpec => "sdtm_spec",
            MissionKind::SdtmProgramming => "sdtm_programming",
            MissionKind::AdamSpec => "adam_spec",
            MissionKind::AdamProgramming => "adam_programming",
            MissionKind::Tfl => "tfl",
        }
    }
}

impl std::fmt::Display for MissionKind {
    /// The kind as it is spelled on the wire, so that an error naming
    /// it names the thing a caller would type.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for MissionKind {
    type Err = DomainError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "crf" => Ok(MissionKind::Crf),
            "sdtm_spec" => Ok(MissionKind::SdtmSpec),
            "sdtm_programming" => Ok(MissionKind::SdtmProgramming),
            "adam_spec" => Ok(MissionKind::AdamSpec),
            "adam_programming" => Ok(MissionKind::AdamProgramming),
            "tfl" => Ok(MissionKind::Tfl),
            other => Err(DomainError::UnknownMissionKind(other.to_string())),
        }
    }
}

impl TryFrom<&str> for MissionKind {
    type Error = DomainError;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}
