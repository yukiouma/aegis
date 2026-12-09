use async_trait::async_trait;
use chrono::{DateTime, Utc};

use super::error::DomainError;

/// A form within a `CrfVersion`. Forms are the outer grouping
/// of items, options, units, domain-annotations, and
/// annotations. Cascade-deleted with their parent version.
#[derive(Clone, PartialEq, Eq)]
pub struct CrfForm {
    pub id: i64,
    pub version_id: i64,
    pub code: String,
    pub name: String,
    pub order: i32,
    pub not_submitted: bool,
    pub approved: bool,
    /// Whether this form is reference material — the material
    /// offered to the user or the AI mapping CRF contents onto
    /// SDTM. A form is marked through [`CrfFormRepository::
    /// set_reference`] and nowhere else; a newly-created form is
    /// never reference material.
    pub reference: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl std::fmt::Debug for CrfForm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CrfForm")
            .field("id", &self.id)
            .field("version_id", &self.version_id)
            .field("code", &self.code)
            .field("name", &self.name)
            .field("order", &self.order)
            .field("not_submitted", &self.not_submitted)
            .field("approved", &self.approved)
            .field("reference", &self.reference)
            .field("created_at", &self.created_at)
            .field("updated_at", &self.updated_at)
            .finish()
    }
}

impl CrfForm {
    /// Validating constructor used by the domain layer.
    /// Rejects empty / whitespace `code` and `name`.
    ///
    /// A new form is never reference material: the flag is set
    /// only through [`CrfFormRepository::set_reference`], so the
    /// constructor does not take it.
    pub fn new(
        version_id: i64,
        code: String,
        name: String,
        order: i32,
        not_submitted: bool,
        approved: bool,
    ) -> Result<Self, DomainError> {
        if code.trim().is_empty() {
            return Err(DomainError::EmptyCode);
        }
        if name.trim().is_empty() {
            return Err(DomainError::EmptyName);
        }
        Ok(Self {
            id: 0,
            version_id,
            code,
            name,
            order,
            not_submitted,
            approved,
            reference: false,
            created_at: DateTime::<Utc>::from_timestamp(0, 0).unwrap(),
            updated_at: DateTime::<Utc>::from_timestamp(0, 0).unwrap(),
        })
    }

    /// Bypasses validation. Reserved for the adapter layer
    /// when materialising rows from persistence.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn for_repository(
        id: i64,
        version_id: i64,
        code: String,
        name: String,
        order: i32,
        not_submitted: bool,
        approved: bool,
        reference: bool,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            version_id,
            code,
            name,
            order,
            not_submitted,
            approved,
            reference,
            created_at,
            updated_at,
        }
    }
}

/// Input DTO for `CrfFormRepository::create`.
#[derive(Debug, Clone)]
pub struct CrfFormNew {
    pub version_id: i64,
    pub code: String,
    pub name: String,
    pub order: i32,
    pub not_submitted: bool,
    pub approved: bool,
}

/// Input DTO for `CrfFormRepository::update`. Every field
/// except `id` is optional. The `approved` flag is intentionally
/// not exposed here — toggling approval has its own port method
/// (`set_approved`) and its own dedicated endpoint. The
/// `reference` flag is likewise not exposed: it has
/// `set_reference` and its own dedicated endpoint.
#[derive(Debug, Clone, Default)]
pub struct CrfFormUpdate {
    pub id: i64,
    pub code: Option<String>,
    pub name: Option<String>,
    pub order: Option<i32>,
    pub not_submitted: Option<bool>,
}

/// Persistence port for the `CrfForm` aggregate.
#[async_trait]
pub trait CrfFormRepository: Send + Sync {
    async fn create(&self, input: CrfFormNew) -> Result<CrfForm, DomainError>;
    async fn find_by_id(&self, id: i64) -> Result<CrfForm, DomainError>;
    async fn list_by_version(&self, version_id: i64) -> Result<Vec<CrfForm>, DomainError>;
    async fn update(&self, input: CrfFormUpdate) -> Result<CrfForm, DomainError>;
    async fn delete(&self, id: i64) -> Result<(), DomainError>;
    async fn search_by_version(
        &self,
        version_id: i64,
        fragment: &str,
    ) -> Result<Vec<CrfForm>, DomainError>;
    /// Toggle the `approved` flag on a form. Returns
    /// `DomainError::CrfFormNotFound(id)` if the row is missing.
    async fn set_approved(&self, id: i64, approved: bool) -> Result<CrfForm, DomainError>;
    /// Toggle the `reference` flag on a form. Returns
    /// `DomainError::CrfFormNotFound(id)` if the row is missing.
    async fn set_reference(&self, id: i64, reference: bool) -> Result<CrfForm, DomainError>;
    /// Every form carrying the `reference` flag, across every
    /// project and version. Ordered by owning version, then form
    /// order, then identifier, so the same set always comes back in
    /// the same sequence.
    async fn list_by_reference(&self) -> Result<Vec<CrfForm>, DomainError>;
}
