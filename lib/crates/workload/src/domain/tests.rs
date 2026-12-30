//! Tests for the domain layer.
//!
//! The domain owns two rules: a count of units is never negative, and
//! a user with no unit in either kind is not carrying anything.

use super::{DomainError, Workload};

#[test]
fn a_workload_rejects_an_empty_user_code() {
    let err = Workload::new("  ".to_string(), "Alice".to_string(), 1, 0).unwrap_err();
    assert!(matches!(err, DomainError::EmptyUserCode));
}

#[test]
fn a_workload_rejects_a_negative_mission_count() {
    let err = Workload::new("u1".to_string(), "Alice".to_string(), -1, 0).unwrap_err();
    assert!(matches!(err, DomainError::NegativeWorkload));
}

#[test]
fn a_workload_rejects_a_negative_leader_count() {
    let err = Workload::new("u1".to_string(), "Alice".to_string(), 0, -1).unwrap_err();
    assert!(matches!(err, DomainError::NegativeWorkload));
}

#[test]
fn a_workload_with_no_units_in_either_kind_is_empty() {
    let workload = Workload::new("u1".to_string(), "Alice".to_string(), 0, 0).unwrap();
    assert!(workload.is_empty());
}

#[test]
fn a_workload_with_a_unit_in_one_kind_is_not_empty() {
    let mission_only = Workload::new("u1".to_string(), "Alice".to_string(), 1, 0).unwrap();
    assert!(!mission_only.is_empty());

    let leader_only = Workload::new("u2".to_string(), "Bob".to_string(), 0, 2).unwrap();
    assert!(!leader_only.is_empty());
}
