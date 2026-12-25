//! Live-DB round-trips for the crf crate.
//!
//! `#[ignore]`-gated. Requires `AEGIS_TEST_DATABASE_URL` (the
//! workspace-shared connection URL — same convention as
//! `auth/tests/integration_persistence.rs` and
//! `project/tests/integration_persistence.rs`).
//! Drops all `crf_*` tables + `_sqlx_migrations` before each
//! run (destructive on purpose, per the project convention).
//!
//! These tests exercise the persistence layer directly via
//! the `*RepoPg` types — going through the full
//! `CrfServiceImpl` facade would require a working
//! `ProjectService` mock, which is the domain of the
//! facade-level unit tests.
//!
//! Run with:
//!   `cargo test -p crf --test integration_persistence -- --ignored --test-threads=1`

use std::sync::atomic::{AtomicI64, Ordering};

use crf::{
    Annotation, AnnotationOwner, AnnotationRepoPg, AnnotationRepository, CrfFormNew, CrfFormRepoPg,
    CrfFormRepository, CrfItemKind, CrfItemNew, CrfItemRepoPg, CrfItemRepository, CrfOptionNew,
    CrfOptionRepoPg, CrfOptionRepository, CrfUnitNew, CrfUnitRepoPg, CrfUnitRepository, CrfVersion,
    CrfVersionNew, CrfVersionRepoPg, CrfVersionRepository, DomainAnnotationNew,
    DomainAnnotationRepoPg, DomainAnnotationRepository, DomainError,
};

static ID_GEN: AtomicI64 = AtomicI64::new(0);

fn unique_suffix() -> String {
    let n = ID_GEN.fetch_add(1, Ordering::SeqCst);
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{}_{}", ts, n)
}

async fn connect() -> sqlx::PgPool {
    let _ = dotenvy::dotenv();
    let url = std::env::var("AEGIS_TEST_DATABASE_URL").unwrap_or_else(|_| {
        panic!(
            "AEGIS_TEST_DATABASE_URL must be set to run integration_persistence tests \
             (cargo test -p crf -- --ignored --test-threads=1)"
        )
    });
    let pool = sqlx::postgres::PgPoolOptions::new()
        .connect(&url)
        .await
        .expect("connect to Postgres");

    // Destructive reset: drop everything crf-related.
    sqlx::query(
        "DROP TABLE IF EXISTS crf_annotations, crf_domain_annotations, crf_units, \
         crf_options, crf_items, crf_forms, crf_versions, _sqlx_migrations CASCADE",
    )
    .execute(&pool)
    .await
    .expect("drop all crf_* tables + _sqlx_migrations");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("run migrations");

    pool
}

#[tokio::test]
#[ignore]
async fn cascade_delete_form_with_version() {
    let pool = connect().await;
    let versions = CrfVersionRepoPg::new(pool.clone());
    let forms = CrfFormRepoPg::new(pool.clone());

    let suffix = unique_suffix();
    let v = versions
        .create(CrfVersionNew {
            project_code: format!("P_{suffix}"),
            name: "v1".into(),
        })
        .await
        .unwrap();
    let f = forms
        .create(CrfFormNew {
            version_id: v.id,
            code: format!("F_{suffix}"),
            name: "Form 1".into(),
            order: 0,
            not_submitted: false,
            approved: false,
        })
        .await
        .unwrap();

    // Drop the version — the form should disappear via FK CASCADE.
    sqlx::query("DELETE FROM crf_versions WHERE id = $1")
        .bind(v.id)
        .execute(&pool)
        .await
        .unwrap();

    let fetched = forms.find_by_id(f.id).await;
    assert!(
        matches!(fetched, Err(DomainError::CrfFormNotFound(id)) if id == f.id),
        "form should cascade-delete with version; got {fetched:?}"
    );
}

#[tokio::test]
#[ignore]
async fn unique_project_code_name_per_version() {
    let pool = connect().await;
    let versions = CrfVersionRepoPg::new(pool.clone());

    let suffix = unique_suffix();
    let code = format!("P_{suffix}");

    versions
        .create(CrfVersionNew {
            project_code: code.clone(),
            name: "v1".into(),
        })
        .await
        .unwrap();
    // Same (project_code, name) → unique constraint rejects.
    let dup = versions
        .create(CrfVersionNew {
            project_code: code,
            name: "v1".into(),
        })
        .await;
    assert!(dup.is_err(), "duplicate (project_code, name) must fail");
}

#[tokio::test]
#[ignore]
async fn polymorphic_owner_check_rejects_two_owners() {
    let pool = connect().await;
    let versions = CrfVersionRepoPg::new(pool.clone());
    let forms = CrfFormRepoPg::new(pool.clone());
    let items = CrfItemRepoPg::new(pool.clone());
    let domain_annotations = DomainAnnotationRepoPg::new(pool.clone());

    let suffix = unique_suffix();
    let v = versions
        .create(CrfVersionNew {
            project_code: format!("P_{suffix}"),
            name: "v1".into(),
        })
        .await
        .unwrap();
    let f = forms
        .create(CrfFormNew {
            version_id: v.id,
            code: format!("F_{suffix}"),
            name: "F".into(),
            order: 0,
            not_submitted: false,
            approved: false,
        })
        .await
        .unwrap();
    let it = items
        .create(CrfItemNew {
            form_id: f.id,
            code: format!("I_{suffix}"),
            name: "I".into(),
            kind: CrfItemKind::Text,
            order: 0,
            not_submitted: false,
        })
        .await
        .unwrap();
    let d = domain_annotations
        .create(DomainAnnotationNew {
            form_id: f.id,
            name: format!("D_{suffix}"),
            description: "d".into(),
        })
        .await
        .unwrap();

    // Try to insert an annotation with TWO owners via direct SQL —
    // the CHECK constraint must reject this.
    let res: Result<(i64,), _> = sqlx::query_as(
        "INSERT INTO crf_annotations \
         (domain_annotation_id, content, assign, form_id, item_id) \
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(d.id)
    .bind("x")
    .bind(false)
    .bind(f.id)
    .bind(it.id)
    .fetch_one(&pool)
    .await;
    assert!(res.is_err(), "CHECK constraint should reject two owners");

    // Valid case: insert with exactly one owner.
    let a: (i64,) = sqlx::query_as(
        "INSERT INTO crf_annotations \
         (domain_annotation_id, content, assign, form_id) \
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(d.id)
    .bind("only form owner")
    .bind(false)
    .bind(f.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(a.0 > 0);
}

#[tokio::test]
#[ignore]
async fn options_cascade_delete_with_item() {
    let pool = connect().await;
    let versions = CrfVersionRepoPg::new(pool.clone());
    let forms = CrfFormRepoPg::new(pool.clone());
    let items = CrfItemRepoPg::new(pool.clone());
    let options = CrfOptionRepoPg::new(pool.clone());

    let suffix = unique_suffix();
    let v = versions
        .create(CrfVersionNew {
            project_code: format!("P_{suffix}"),
            name: "v1".into(),
        })
        .await
        .unwrap();
    let f = forms
        .create(CrfFormNew {
            version_id: v.id,
            code: format!("F_{suffix}"),
            name: "F".into(),
            order: 0,
            not_submitted: false,
            approved: false,
        })
        .await
        .unwrap();
    let it = items
        .create(CrfItemNew {
            form_id: f.id,
            code: format!("I_{suffix}"),
            name: "I".into(),
            kind: CrfItemKind::Text,
            order: 0,
            not_submitted: false,
        })
        .await
        .unwrap();
    options
        .create(CrfOptionNew {
            item_id: it.id,
            value: "yes".into(),
            not_submitted: false,
        })
        .await
        .unwrap();

    sqlx::query("DELETE FROM crf_items WHERE id = $1")
        .bind(it.id)
        .execute(&pool)
        .await
        .unwrap();

    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM crf_options WHERE item_id = $1")
        .bind(it.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0, "options should cascade-delete with item");
}

#[tokio::test]
#[ignore]
async fn units_cascade_delete_with_item() {
    let pool = connect().await;
    let versions = CrfVersionRepoPg::new(pool.clone());
    let forms = CrfFormRepoPg::new(pool.clone());
    let items = CrfItemRepoPg::new(pool.clone());
    let units = CrfUnitRepoPg::new(pool.clone());

    let suffix = unique_suffix();
    let v = versions
        .create(CrfVersionNew {
            project_code: format!("P_{suffix}"),
            name: "v1".into(),
        })
        .await
        .unwrap();
    let f = forms
        .create(CrfFormNew {
            version_id: v.id,
            code: format!("F_{suffix}"),
            name: "F".into(),
            order: 0,
            not_submitted: false,
            approved: false,
        })
        .await
        .unwrap();
    let it = items
        .create(CrfItemNew {
            form_id: f.id,
            code: format!("I_{suffix}"),
            name: "I".into(),
            kind: CrfItemKind::Text,
            order: 0,
            not_submitted: false,
        })
        .await
        .unwrap();
    units
        .create(CrfUnitNew {
            item_id: it.id,
            value: "mg".into(),
            not_submitted: false,
        })
        .await
        .unwrap();

    sqlx::query("DELETE FROM crf_items WHERE id = $1")
        .bind(it.id)
        .execute(&pool)
        .await
        .unwrap();

    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM crf_units WHERE item_id = $1")
        .bind(it.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0, "units should cascade-delete with item");
}

// Verify each polymorphic owner variant can be constructed and
// inserted via the appropriate FK column.
#[tokio::test]
#[ignore]
async fn polymorphic_owner_round_trip() {
    let pool = connect().await;
    let versions = CrfVersionRepoPg::new(pool.clone());
    let forms = CrfFormRepoPg::new(pool.clone());
    let items = CrfItemRepoPg::new(pool.clone());
    let options = CrfOptionRepoPg::new(pool.clone());
    let units = CrfUnitRepoPg::new(pool.clone());
    let domain_annotations = DomainAnnotationRepoPg::new(pool.clone());

    let suffix = unique_suffix();
    let v = versions
        .create(CrfVersionNew {
            project_code: format!("P_{suffix}"),
            name: "v1".into(),
        })
        .await
        .unwrap();
    let f = forms
        .create(CrfFormNew {
            version_id: v.id,
            code: format!("F_{suffix}"),
            name: "F".into(),
            order: 0,
            not_submitted: false,
            approved: false,
        })
        .await
        .unwrap();
    let it = items
        .create(CrfItemNew {
            form_id: f.id,
            code: format!("I_{suffix}"),
            name: "I".into(),
            kind: CrfItemKind::Text,
            order: 0,
            not_submitted: false,
        })
        .await
        .unwrap();
    let o = options
        .create(CrfOptionNew {
            item_id: it.id,
            value: "yes".into(),
            not_submitted: false,
        })
        .await
        .unwrap();
    let u = units
        .create(CrfUnitNew {
            item_id: it.id,
            value: "mg".into(),
            not_submitted: false,
        })
        .await
        .unwrap();
    let d = domain_annotations
        .create(DomainAnnotationNew {
            form_id: f.id,
            name: format!("D_{suffix}"),
            description: "d".into(),
        })
        .await
        .unwrap();

    // Compose one annotation per owner kind, verify each row
    // exists with the correct owner column. Each variant uses a
    // literal SQL string so we satisfy `sqlx`'s SqlSafeStr bound.
    for (owner_kind, id) in [
        (AnnotationOwner::Form { id: f.id }, f.id),
        (AnnotationOwner::Item { id: it.id }, it.id),
        (AnnotationOwner::Option { id: o.id }, o.id),
        (AnnotationOwner::Unit { id: u.id }, u.id),
    ] {
        let annotation = match owner_kind {
            AnnotationOwner::Form { id } => Annotation::for_form(d.id, "x".into(), false, id),
            AnnotationOwner::Item { id } => Annotation::for_item(d.id, "x".into(), false, id),
            AnnotationOwner::Option { id } => Annotation::for_option(d.id, "x".into(), false, id),
            AnnotationOwner::Unit { id } => Annotation::for_unit(d.id, "x".into(), false, id),
        };
        assert!(annotation.is_ok(), "polymorphic constructor should succeed");

        let inserted: (i64,) = match owner_kind {
            AnnotationOwner::Form { .. } => sqlx::query_as(
                "INSERT INTO crf_annotations (domain_annotation_id, content, assign, form_id) \
                 VALUES ($1, $2, $3, $4) RETURNING id",
            )
            .bind(d.id)
            .bind("content")
            .bind(false)
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap(),
            AnnotationOwner::Item { .. } => sqlx::query_as(
                "INSERT INTO crf_annotations (domain_annotation_id, content, assign, item_id) \
                 VALUES ($1, $2, $3, $4) RETURNING id",
            )
            .bind(d.id)
            .bind("content")
            .bind(false)
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap(),
            AnnotationOwner::Option { .. } => sqlx::query_as(
                "INSERT INTO crf_annotations (domain_annotation_id, content, assign, option_id) \
                 VALUES ($1, $2, $3, $4) RETURNING id",
            )
            .bind(d.id)
            .bind("content")
            .bind(false)
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap(),
            AnnotationOwner::Unit { .. } => sqlx::query_as(
                "INSERT INTO crf_annotations (domain_annotation_id, content, assign, unit_id) \
                 VALUES ($1, $2, $3, $4) RETURNING id",
            )
            .bind(d.id)
            .bind("content")
            .bind(false)
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap(),
        };
        assert!(inserted.0 > 0);
    }
}

// Reference the CrfVersion aggregate constructor so the
// domain types stay compiled.
#[test]
fn domain_aggregates_construct() {
    let _ = CrfVersion::new("P1".into(), "v1".into()).unwrap();
}

// Exercise every new batch port method against Postgres. The
// seed uses raw SQL for annotations (matching the
// `polymorphic_owner_round_trip` convention so each FK column
// gets the right literal query and the polymorphic CHECK
// constraint is satisfied).
#[tokio::test]
#[ignore]
async fn get_form_detail_batch_ports_round_trip() {
    let pool = connect().await;
    let versions = CrfVersionRepoPg::new(pool.clone());
    let forms = CrfFormRepoPg::new(pool.clone());
    let items = CrfItemRepoPg::new(pool.clone());
    let options = CrfOptionRepoPg::new(pool.clone());
    let units = CrfUnitRepoPg::new(pool.clone());
    let domain_annotations = DomainAnnotationRepoPg::new(pool.clone());
    let annotations = AnnotationRepoPg::new(pool.clone());

    let suffix = unique_suffix();
    let v = versions
        .create(CrfVersionNew {
            project_code: format!("P_{suffix}"),
            name: "v1".into(),
        })
        .await
        .unwrap();
    let f = forms
        .create(CrfFormNew {
            version_id: v.id,
            code: format!("F_{suffix}"),
            name: "F".into(),
            order: 0,
            not_submitted: false,
            approved: false,
        })
        .await
        .unwrap();
    let i1 = items
        .create(CrfItemNew {
            form_id: f.id,
            code: format!("I1_{suffix}"),
            name: "I1".into(),
            kind: CrfItemKind::Text,
            order: 0,
            not_submitted: false,
        })
        .await
        .unwrap();
    let i2 = items
        .create(CrfItemNew {
            form_id: f.id,
            code: format!("I2_{suffix}"),
            name: "I2".into(),
            kind: CrfItemKind::Text,
            order: 1,
            not_submitted: false,
        })
        .await
        .unwrap();
    let o1 = options
        .create(CrfOptionNew {
            item_id: i1.id,
            value: "yes".into(),
            not_submitted: false,
        })
        .await
        .unwrap();
    let u1 = units
        .create(CrfUnitNew {
            item_id: i1.id,
            value: "mg".into(),
            not_submitted: false,
        })
        .await
        .unwrap();
    let d = domain_annotations
        .create(DomainAnnotationNew {
            form_id: f.id,
            name: format!("D_{suffix}"),
            description: "d".into(),
        })
        .await
        .unwrap();

    // Insert one annotation per layer via raw SQL (the
    // polymorphic CHECK constraint needs exactly one FK).
    sqlx::query_as::<_, (i64,)>(
        "INSERT INTO crf_annotations (form_id, domain_annotation_id, content, assign)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(f.id)
    .bind(d.id)
    .bind("form-level")
    .bind(false)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query_as::<_, (i64,)>(
        "INSERT INTO crf_annotations (item_id, domain_annotation_id, content, assign)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(i1.id)
    .bind(d.id)
    .bind("item-1")
    .bind(false)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query_as::<_, (i64,)>(
        "INSERT INTO crf_annotations (option_id, domain_annotation_id, content, assign)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(o1.id)
    .bind(d.id)
    .bind("option-1")
    .bind(false)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query_as::<_, (i64,)>(
        "INSERT INTO crf_annotations (unit_id, domain_annotation_id, content, assign)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(u1.id)
    .bind(d.id)
    .bind("unit-1")
    .bind(false)
    .fetch_one(&pool)
    .await
    .unwrap();

    // Exercise every new batch port.
    let item_ids = vec![i1.id, i2.id];
    let batch_opts = options.list_by_items(&item_ids).await.unwrap();
    assert_eq!(batch_opts.len(), 1, "i1 has one option");
    assert_eq!(batch_opts[0].id, o1.id);

    let batch_units = units.list_by_items(&item_ids).await.unwrap();
    assert_eq!(batch_units.len(), 1);
    assert_eq!(batch_units[0].id, u1.id);

    let batch_item_anns = annotations.list_by_items(&item_ids).await.unwrap();
    assert_eq!(batch_item_anns.len(), 1);
    assert_eq!(
        batch_item_anns[0].owner,
        AnnotationOwner::Item { id: i1.id }
    );

    let batch_opt_anns = annotations.list_by_options(&[o1.id]).await.unwrap();
    assert_eq!(batch_opt_anns.len(), 1);
    assert_eq!(
        batch_opt_anns[0].owner,
        AnnotationOwner::Option { id: o1.id }
    );

    let batch_unit_anns = annotations.list_by_units(&[u1.id]).await.unwrap();
    assert_eq!(batch_unit_anns.len(), 1);
    assert_eq!(
        batch_unit_anns[0].owner,
        AnnotationOwner::Unit { id: u1.id }
    );

    // Empty-input short-circuit.
    let empty_opts = options.list_by_items(&[]).await.unwrap();
    assert!(empty_opts.is_empty());
    let empty_item_anns = annotations.list_by_items(&[]).await.unwrap();
    assert!(empty_item_anns.is_empty());
}

#[tokio::test]
#[ignore]
async fn get_form_detail_missing_form_returns_not_found() {
    let pool = connect().await;
    let forms = CrfFormRepoPg::new(pool);
    let result = forms.find_by_id(99_999_999).await;
    assert!(matches!(
        result,
        Err(DomainError::CrfFormNotFound(99_999_999))
    ));
}

#[tokio::test]
#[ignore]
async fn set_approved_toggles_flag_and_404s_on_unknown_id() {
    let pool = connect().await;
    let versions = CrfVersionRepoPg::new(pool.clone());
    let forms = CrfFormRepoPg::new(pool);

    let suffix = unique_suffix();
    let v = versions
        .create(CrfVersionNew {
            project_code: format!("P_{suffix}"),
            name: "v1".into(),
        })
        .await
        .unwrap();
    let f = forms
        .create(CrfFormNew {
            version_id: v.id,
            code: format!("F_{suffix}"),
            name: "Form 1".into(),
            order: 0,
            not_submitted: false,
            approved: false,
        })
        .await
        .unwrap();
    assert!(
        !f.approved,
        "newly-created forms default to approved = false"
    );

    // Toggle on.
    let approved = forms.set_approved(f.id, true).await.unwrap();
    assert!(approved.approved, "set_approved(true) flips the flag");
    assert_eq!(approved.id, f.id);

    // Re-fetch — change is persisted.
    let fetched = forms.find_by_id(f.id).await.unwrap();
    assert!(fetched.approved, "re-fetched form reflects approved = true");

    // Toggle off.
    let unapproved = forms.set_approved(f.id, false).await.unwrap();
    assert!(!unapproved.approved, "set_approved(false) flips it back");

    // Missing id surfaces as CrfFormNotFound.
    let missing = forms.set_approved(99_999_999, true).await;
    assert!(matches!(
        missing,
        Err(DomainError::CrfFormNotFound(99_999_999))
    ));
}

#[tokio::test]
#[ignore]
async fn list_by_reference_returns_only_marked_forms_in_a_stable_order() {
    let pool = connect().await;
    let versions = CrfVersionRepoPg::new(pool.clone());
    let forms = CrfFormRepoPg::new(pool);

    let suffix = unique_suffix();
    let v1 = versions
        .create(CrfVersionNew {
            project_code: format!("P_{suffix}"),
            name: "v1".into(),
        })
        .await
        .unwrap();
    let v2 = versions
        .create(CrfVersionNew {
            project_code: format!("P_{suffix}"),
            name: "v2".into(),
        })
        .await
        .unwrap();

    let make_form = |version_id: i64, code: &str| CrfFormNew {
        version_id,
        code: format!("{code}_{suffix}"),
        name: "Form".into(),
        order: 0,
        not_submitted: false,
        approved: false,
    };
    let f1 = forms.create(make_form(v1.id, "F1")).await.unwrap();
    let f2 = forms.create(make_form(v1.id, "F2")).await.unwrap();
    let f3 = forms.create(make_form(v2.id, "F3")).await.unwrap();

    // Mark one form in each version; leave the third unmarked.
    forms.set_reference(f1.id, true).await.unwrap();
    forms.set_reference(f3.id, true).await.unwrap();

    let listed = forms.list_by_reference().await.unwrap();
    let ids: Vec<i64> = listed.iter().map(|f| f.id).collect();
    assert_eq!(
        ids,
        vec![f1.id, f3.id],
        "only the marked forms are listed, ordered by owning version"
    );
    assert!(
        !ids.contains(&f2.id),
        "an unmarked form is not reference material"
    );
    assert!(listed.iter().all(|f| f.reference));

    // The order is stable across reads.
    let again = forms.list_by_reference().await.unwrap();
    let again_ids: Vec<i64> = again.iter().map(|f| f.id).collect();
    assert_eq!(ids, again_ids, "the list order is stable");
}

#[tokio::test]
#[ignore]
async fn set_reference_toggles_flag_and_404s_on_unknown_id() {
    let pool = connect().await;
    let versions = CrfVersionRepoPg::new(pool.clone());
    let forms = CrfFormRepoPg::new(pool);

    let suffix = unique_suffix();
    let v = versions
        .create(CrfVersionNew {
            project_code: format!("P_{suffix}"),
            name: "v1".into(),
        })
        .await
        .unwrap();
    let f = forms
        .create(CrfFormNew {
            version_id: v.id,
            code: format!("F_{suffix}"),
            name: "Form 1".into(),
            order: 0,
            not_submitted: false,
            approved: false,
        })
        .await
        .unwrap();
    assert!(
        !f.reference,
        "newly-created forms default to reference = false"
    );

    // Toggle on.
    let marked = forms.set_reference(f.id, true).await.unwrap();
    assert!(marked.reference, "set_reference(true) flips the flag");
    assert_eq!(marked.id, f.id);

    // Re-fetch — the change is persisted.
    let fetched = forms.find_by_id(f.id).await.unwrap();
    assert!(
        fetched.reference,
        "re-fetched form reflects reference = true"
    );

    // Toggle off.
    let unmarked = forms.set_reference(f.id, false).await.unwrap();
    assert!(!unmarked.reference, "set_reference(false) flips it back");

    // Missing id surfaces as CrfFormNotFound.
    let missing = forms.set_reference(99_999_999, true).await;
    assert!(matches!(
        missing,
        Err(DomainError::CrfFormNotFound(99_999_999))
    ));
}

#[tokio::test]
#[ignore]
async fn set_active_toggles_flag_and_404s_on_unknown_id() {
    let pool = connect().await;
    let versions = CrfVersionRepoPg::new(pool.clone());

    let suffix = unique_suffix();
    let v = versions
        .create(CrfVersionNew {
            project_code: format!("P_{suffix}"),
            name: "v1".into(),
        })
        .await
        .unwrap();
    assert!(
        !v.active,
        "newly-created versions default to active = false"
    );

    // Toggle on.
    let marked = versions.set_active(v.id, true).await.unwrap();
    assert!(marked.active, "set_active(true) flips the flag");
    assert_eq!(marked.id, v.id);

    // Re-fetch — the change is persisted.
    let fetched = versions.find_by_id(v.id).await.unwrap();
    assert!(fetched.active, "re-fetched version reflects active = true");

    // Toggle off.
    let unmarked = versions.set_active(v.id, false).await.unwrap();
    assert!(!unmarked.active, "set_active(false) flips it back");

    // Re-fetch — the change is persisted on the way off too.
    let fetched_again = versions.find_by_id(v.id).await.unwrap();
    assert!(
        !fetched_again.active,
        "re-fetched version reflects active = false"
    );

    // Missing id surfaces as CrfVersionNotFound.
    let missing = versions.set_active(99_999_999, true).await;
    assert!(matches!(
        missing,
        Err(DomainError::CrfVersionNotFound(99_999_999))
    ));
}

#[tokio::test]
#[ignore]
async fn set_active_switches_the_project_over_to_the_new_version() {
    let pool = connect().await;
    let versions = CrfVersionRepoPg::new(pool.clone());

    let suffix = unique_suffix();
    let code = format!("P_{suffix}");
    let other_code = format!("P_{suffix}_other");

    let first = versions
        .create(CrfVersionNew {
            project_code: code.clone(),
            name: "v1".into(),
        })
        .await
        .unwrap();
    let second = versions
        .create(CrfVersionNew {
            project_code: code.clone(),
            name: "v2".into(),
        })
        .await
        .unwrap();
    let elsewhere = versions
        .create(CrfVersionNew {
            project_code: other_code,
            name: "v1".into(),
        })
        .await
        .unwrap();

    versions.set_active(first.id, true).await.unwrap();
    versions.set_active(second.id, true).await.unwrap();

    // The switch: the project's other active version is deactivated.
    let reloaded_first = versions.find_by_id(first.id).await.unwrap();
    assert!(
        !reloaded_first.active,
        "the project's other active version is deactivated"
    );
    let reloaded_second = versions.find_by_id(second.id).await.unwrap();
    assert!(
        reloaded_second.active,
        "the new version is the one in force"
    );

    // Another project is untouched. Its version is made active first,
    // so that the assertion bites: an implementation that deactivated
    // every active version in every project would pass a weaker test.
    versions.set_active(elsewhere.id, true).await.unwrap();
    versions.set_active(second.id, true).await.unwrap();

    let reloaded_elsewhere = versions.find_by_id(elsewhere.id).await.unwrap();
    assert!(
        reloaded_elsewhere.active,
        "a version in another project is untouched"
    );
}

#[tokio::test]
#[ignore]
async fn clearing_the_flag_leaves_the_projects_other_versions_alone() {
    let pool = connect().await;
    let versions = CrfVersionRepoPg::new(pool.clone());

    let suffix = unique_suffix();
    let code = format!("P_{suffix}");

    let in_force = versions
        .create(CrfVersionNew {
            project_code: code.clone(),
            name: "v1".into(),
        })
        .await
        .unwrap();
    let other = versions
        .create(CrfVersionNew {
            project_code: code,
            name: "v2".into(),
        })
        .await
        .unwrap();

    versions.set_active(in_force.id, true).await.unwrap();

    // Clearing a different version in the same project touches that
    // version alone.
    versions.set_active(other.id, false).await.unwrap();

    let reloaded = versions.find_by_id(in_force.id).await.unwrap();
    assert!(
        reloaded.active,
        "clearing one version leaves the project's other active version alone"
    );
}

#[tokio::test]
#[ignore]
async fn the_database_refuses_two_active_versions_in_one_project() {
    let pool = connect().await;
    let versions = CrfVersionRepoPg::new(pool.clone());

    let suffix = unique_suffix();
    let code = format!("P_{suffix}");

    let first = versions
        .create(CrfVersionNew {
            project_code: code.clone(),
            name: "v1".into(),
        })
        .await
        .unwrap();
    versions.set_active(first.id, true).await.unwrap();

    // Straight past the application's switch: the partial unique
    // index is the backstop that holds the rule.
    let second =
        sqlx::query("INSERT INTO crf_versions (project_code, name, active) VALUES ($1, $2, TRUE)")
            .bind(&code)
            .bind("v2")
            .execute(&pool)
            .await;
    assert!(
        second.is_err(),
        "the database refuses two active versions in one project"
    );
}
