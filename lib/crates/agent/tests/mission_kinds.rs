//! The mission kinds an assignment may name.
//!
//! The agent crate cannot see the mission crate's kinds — no business
//! crate depends on another — so the agent crate holds its own list of
//! the mission kinds an assignment may name. These tests are where the
//! two are checked against each other.

use std::str::FromStr;

use agent::AgentMissionKind;
use apis::mission::MissionKind;

/// The mission crate's kinds, spelled the way it spells them.
///
/// The list is written out here rather than read from the agent crate,
/// so that the test says what it expects rather than agreeing with
/// whatever the code happens to hold.
const MISSION_KINDS: [&str; 4] = ["crf", "sdtm", "adam", "tfl"];

#[test]
fn an_assignment_may_name_every_mission_kind() {
    for kind in MISSION_KINDS {
        // The mission crate holds this kind…
        assert!(
            MissionKind::from_str(kind).is_ok(),
            "the mission crate does not hold the kind {kind}"
        );
        // …and an assignment may name it.
        assert!(
            AgentMissionKind::Assignment
                .validate_mission_code(kind)
                .is_ok(),
            "an assignment may not name the kind {kind}"
        );
    }
}

#[test]
fn the_kinds_an_assignment_may_name_are_the_mission_kinds() {
    assert_eq!(
        AgentMissionKind::ASSIGNMENT_MISSION_KINDS,
        MISSION_KINDS,
        "the kinds an assignment may name have drifted from the mission crate's"
    );
}
