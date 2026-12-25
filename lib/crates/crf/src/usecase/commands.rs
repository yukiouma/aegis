//! Command DTOs accepted by `CrfUsecase`. Each `Create*` /
//! `Update*` mirrors a `apis::crf::Create*Request` /
//! `Update*Request` 1:1 so the facade can `From`-convert at
//! the boundary without losing data.

use crate::domain::{
    AnnotationOwner, CrfBulkCreateForm as DomainCrfBulkCreateForm, CrfFormNew, CrfItemKind,
    CrfItemNew, CrfItemUpdate as DomainCrfItemUpdate, CrfOptionNew, CrfUnitNew,
};

// ---- CrfVersion ----

pub struct CreateCrfVersion {
    pub project_code: String,
    pub name: String,
}

#[derive(Default)]
pub struct UpdateCrfVersion {
    pub id: i64,
    pub name: Option<String>,
}

/// Set whether a CRF version is the one in force for its project.
///
/// Activating a version deactivates the project's other active
/// version, in one transaction, so that at most one version in a
/// project is active. A project may have no active version.
pub struct SetCrfVersionActive {
    pub id: i64,
    pub active: bool,
}

// ---- CrfForm ----

pub struct CreateCrfForm {
    pub version_id: i64,
    pub code: String,
    pub name: String,
    pub order: i32,
    pub not_submitted: bool,
    pub approved: bool,
}

#[derive(Default)]
pub struct UpdateCrfForm {
    pub id: i64,
    pub code: Option<String>,
    pub name: Option<String>,
    pub order: Option<i32>,
    pub not_submitted: Option<bool>,
}

/// Toggle the `approved` flag on a CRF form. The gate (zero open
/// issues) is enforced by the Tauri command, not here — this
/// usecase is intentionally simple and does not compose
/// mission / issue services.
pub struct SetCrfApproved {
    pub id: i64,
    pub approved: bool,
}

/// Toggle the `reference` flag on a CRF form — the material
/// offered to the user or the AI mapping CRF contents onto SDTM.
///
/// The gate (root or admin only) is enforced by the HTTP handler,
/// not here: the usecase composes no other services.
pub struct SetCrfReference {
    pub id: i64,
    pub reference: bool,
}

// ---- CrfItem ----

pub struct CreateCrfItem {
    pub form_id: i64,
    pub code: String,
    pub name: String,
    pub kind: CrfItemKind,
    pub order: i32,
    pub not_submitted: bool,
}

#[derive(Default)]
pub struct UpdateCrfItem {
    pub id: i64,
    pub code: Option<String>,
    pub name: Option<String>,
    pub kind: Option<CrfItemKind>,
    pub order: Option<i32>,
    pub not_submitted: Option<bool>,
}

impl UpdateCrfItem {
    /// Convert to the domain `CrfItemUpdate` (which doesn't
    /// carry a `kind` because kind-shape validation re-reads
    /// the item from the repo).
    pub fn into_domain(self) -> DomainCrfItemUpdate {
        DomainCrfItemUpdate {
            id: self.id,
            code: self.code,
            name: self.name,
            order: self.order,
            not_submitted: self.not_submitted,
        }
    }
}

// ---- CrfOption ----

pub struct CreateCrfOption {
    pub item_id: i64,
    pub value: String,
    pub not_submitted: bool,
}

#[derive(Default)]
pub struct UpdateCrfOption {
    pub id: i64,
    pub value: Option<String>,
    pub not_submitted: Option<bool>,
}

// ---- CrfUnit ----

pub struct CreateCrfUnit {
    pub item_id: i64,
    pub value: String,
    pub not_submitted: bool,
}

#[derive(Default)]
pub struct UpdateCrfUnit {
    pub id: i64,
    pub value: Option<String>,
    pub not_submitted: Option<bool>,
}

// ---- DomainAnnotation ----

pub struct CreateDomainAnnotation {
    pub form_id: i64,
    pub name: String,
    pub description: String,
}

#[derive(Default)]
pub struct UpdateDomainAnnotation {
    pub id: i64,
    pub name: Option<String>,
    pub description: Option<String>,
}

// ---- Annotation ----

pub struct CreateAnnotation {
    pub domain_annotation_id: i64,
    pub content: String,
    pub assign: bool,
    pub owner: AnnotationOwner,
}

#[derive(Default)]
pub struct UpdateAnnotation {
    pub id: i64,
    pub content: Option<String>,
    pub assign: Option<bool>,
}

// ---- Search ----

pub struct SearchCrfFormsByVersion {
    pub version_id: i64,
    pub fragment: String,
}
pub struct SearchCrfItemsByVersion {
    pub version_id: i64,
    pub fragment: String,
}
pub struct SearchCrfOptionsByVersion {
    pub version_id: i64,
    pub fragment: String,
}
pub struct SearchCrfUnitsByVersion {
    pub version_id: i64,
    pub fragment: String,
}
pub struct SearchDomainAnnotationsByVersion {
    pub version_id: i64,
    pub fragment: String,
}
pub struct SearchAnnotationsByVersion {
    pub version_id: i64,
    pub fragment: String,
}

// ---- CrfBulkForm ----

/// Bulk create a form + every item + each item's options + units
/// atomically. Mirrors `apis::crf::BulkCreateCrfFormRequest`.
pub struct CreateCrfBulkForm {
    pub form: CreateCrfForm,
    pub items: Vec<CreateCrfBulkItem>,
}

/// One item in the bulk input plus its options and units. The
/// `item.form_id` field is `0` — the port stamps the real
/// surrogate id on the row at insert time.
pub struct CreateCrfBulkItem {
    pub item: CreateCrfItem,
    pub options: Vec<CreateCrfOption>,
    pub units: Vec<CreateCrfUnit>,
}

impl From<CreateCrfBulkForm> for DomainCrfBulkCreateForm {
    fn from(cmd: CreateCrfBulkForm) -> Self {
        DomainCrfBulkCreateForm {
            form: CrfFormNew {
                version_id: cmd.form.version_id,
                code: cmd.form.code,
                name: cmd.form.name,
                order: cmd.form.order,
                not_submitted: cmd.form.not_submitted,
                approved: cmd.form.approved,
            },
            items: cmd
                .items
                .into_iter()
                .map(|bi| crate::domain::CrfBulkCreateItem {
                    item: CrfItemNew {
                        form_id: 0, // port stamps the real form_id
                        code: bi.item.code,
                        name: bi.item.name,
                        kind: bi.item.kind,
                        order: bi.item.order,
                        not_submitted: bi.item.not_submitted,
                    },
                    options: bi
                        .options
                        .into_iter()
                        .map(|o| CrfOptionNew {
                            item_id: 0, // port stamps the real item_id
                            value: o.value,
                            not_submitted: o.not_submitted,
                        })
                        .collect(),
                    units: bi
                        .units
                        .into_iter()
                        .map(|u| CrfUnitNew {
                            item_id: 0, // port stamps the real item_id
                            value: u.value,
                            not_submitted: u.not_submitted,
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}
