use async_trait::async_trait;
use chrono::{DateTime, Utc};

use super::error::DomainError;

/// A named set of CRF forms for a project, identified by
/// `(project_code, name)`. The name is free-form (typically a
/// `yyyy-mm-dd` workbook sheet suffix but stored as `String`
/// rather than parsed as a `NaiveDate` so a future sheet with a
/// non-date name round-trips intact).
///
/// At most one version in a project is active — the one whose
/// design is in force. A version is activated through
/// [`CrfVersionRepository::set_active`] and nowhere else.
#[derive(Clone, PartialEq, Eq)]
pub struct CrfVersion {
    pub id: i64,
    pub project_code: String,
    pub name: String,
    /// Whether this version is the one in force for its project.
    /// At most one version in a project may be active; a project
    /// may have none.
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl std::fmt::Debug for CrfVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CrfVersion")
            .field("id", &self.id)
            .field("project_code", &self.project_code)
            .field("name", &self.name)
            .field("active", &self.active)
            .field("created_at", &self.created_at)
            .field("updated_at", &self.updated_at)
            .finish()
    }
}

impl CrfVersion {
    /// Validating constructor used by the domain layer.
    /// Rejects empty / whitespace `project_code` and `name`.
    ///
    /// A new version is never active: the flag is set only through
    /// [`CrfVersionRepository::set_active`], so the constructor does
    /// not take it.
    pub fn new(project_code: String, name: String) -> Result<Self, DomainError> {
        if project_code.trim().is_empty() {
            return Err(DomainError::EmptyProjectCode);
        }
        if name.trim().is_empty() {
            return Err(DomainError::EmptyName);
        }
        Ok(Self {
            id: 0,
            project_code,
            name,
            active: false,
            created_at: DateTime::<Utc>::from_timestamp(0, 0).unwrap(),
            updated_at: DateTime::<Utc>::from_timestamp(0, 0).unwrap(),
        })
    }

    /// Bypasses validation. Reserved for the adapter layer when
    /// materialising rows from persistence.
    pub(crate) fn for_repository(
        id: i64,
        project_code: String,
        name: String,
        active: bool,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            project_code,
            name,
            active,
            created_at,
            updated_at,
        }
    }
}

/// Input DTO for `CrfVersionRepository::create`.
#[derive(Debug, Clone)]
pub struct CrfVersionNew {
    pub project_code: String,
    pub name: String,
}

/// Input DTO for `CrfVersionRepository::update`. Only `name`
/// is mutable on a version; `id` identifies the row. The `active`
/// flag is intentionally not exposed here — toggling it has its
/// own port method (`set_active`) and its own dedicated endpoint.
#[derive(Debug, Clone, Default)]
pub struct CrfVersionUpdate {
    pub id: i64,
    pub name: Option<String>,
}

/// Persistence port for the `CrfVersion` aggregate.
#[async_trait]
pub trait CrfVersionRepository: Send + Sync {
    async fn create(&self, input: CrfVersionNew) -> Result<CrfVersion, DomainError>;
    async fn find_by_id(&self, id: i64) -> Result<CrfVersion, DomainError>;
    async fn list_by_project(&self, project_code: &str) -> Result<Vec<CrfVersion>, DomainError>;
    async fn update(&self, input: CrfVersionUpdate) -> Result<CrfVersion, DomainError>;
    async fn delete(&self, id: i64) -> Result<(), DomainError>;
    async fn search_by_version(
        &self,
        project_code: &str,
        fragment: &str,
    ) -> Result<Vec<CrfVersion>, DomainError>;

    /// Set whether a version is the one in force for its project.
    ///
    /// Setting the flag deactivates the project's other active
    /// version and activates this one, in one transaction, so that
    /// at most one version in a project is active. Clearing it
    /// deactivates that version alone and leaves the project's
    /// other versions alone.
    ///
    /// Returns `DomainError::CrfVersionNotFound(id)` if the row is
    /// missing.
    async fn set_active(&self, id: i64, active: bool) -> Result<CrfVersion, DomainError>;
}
