//! Tests for the PostgreSQL adapter.
//!
//! The row-to-domain conversion is the one thing the adapter does that
//! can go wrong, so it is exercised here: a row that is not a
//! workload — a person with no code, or a count that is not a number
//! of units — is refused rather than carried.
//!
//! The adapter owns no schema of its own, so there is no migration
//! file to read and assert against.

use super::row::WorkloadRow;
use crate::domain::{DomainError, Workload};

#[test]
fn a_row_becomes_the_workload_it_describes() {
    let row = WorkloadRow {
        user_code: "u1".to_string(),
        user_name: "Alice".to_string(),
        mission_workload: 3,
        leader_workload: 1,
    };

    let workload = Workload::try_from(row).expect("a row with a code and two counts is a workload");

    assert_eq!(workload.user_code, "u1");
    assert_eq!(workload.user_name, "Alice");
    assert_eq!(workload.mission_workload, 3);
    assert_eq!(workload.leader_workload, 1);
}

#[test]
fn a_row_with_no_code_is_not_a_workload() {
    let row = WorkloadRow {
        user_code: "  ".to_string(),
        user_name: "Alice".to_string(),
        mission_workload: 3,
        leader_workload: 1,
    };

    let err = Workload::try_from(row).unwrap_err();

    assert!(matches!(err, DomainError::EmptyUserCode));
}

#[test]
fn a_row_with_a_negative_count_is_not_a_workload() {
    let row = WorkloadRow {
        user_code: "u1".to_string(),
        user_name: "Alice".to_string(),
        mission_workload: -1,
        leader_workload: 1,
    };

    let err = Workload::try_from(row).unwrap_err();

    assert!(matches!(err, DomainError::NegativeWorkload));
}
