use super::DomainError;

/// The workload of one user.
///
/// Two kinds of work are counted for a user: the **mission workload**
/// — the CRF forms they are waiting on — and the **leader workload**
/// — the projects they lead. Both are counts of units, never of hours.
///
/// A user whose two counts are both zero is not carrying anything, and
/// such a user is not a workload — see [`Workload::is_empty`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workload {
    pub user_code: String,
    pub user_name: String,
    pub mission_workload: i64,
    pub leader_workload: i64,
}

impl Workload {
    /// Build a workload for one user.
    ///
    /// The counts are units of work, so a negative count is not a
    /// count of anything and is rejected rather than carried.
    pub fn new(
        user_code: String,
        user_name: String,
        mission_workload: i64,
        leader_workload: i64,
    ) -> Result<Self, DomainError> {
        if user_code.trim().is_empty() {
            return Err(DomainError::EmptyUserCode);
        }
        if mission_workload < 0 {
            return Err(DomainError::NegativeWorkload);
        }
        if leader_workload < 0 {
            return Err(DomainError::NegativeWorkload);
        }
        Ok(Self {
            user_code,
            user_name,
            mission_workload,
            leader_workload,
        })
    }

    /// Whether the user is carrying nothing in either kind.
    ///
    /// The rule that decides who is on the page: a user with no unit
    /// of mission workload and no unit of leader workload is not in
    /// the answer.
    pub fn is_empty(&self) -> bool {
        self.mission_workload == 0 && self.leader_workload == 0
    }
}
