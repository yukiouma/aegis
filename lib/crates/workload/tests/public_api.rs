//! Public-API compile test for the `workload` crate.
//!
//! This test does NOT connect to PostgreSQL. Its only job is to
//! type-check the documented public surface and the constructor
//! dependency chain `WorkloadRepo::new(pool) -> WorkloadUsecase::new(repo)`.
//!
//! We want the test to type-check the dependency chain without
//! performing I/O, so we hold `WorkloadRepo::new` and
//! `WorkloadUsecase::new` as function pointers. The `fn(PgPool) -> _` /
//! `fn(R) -> _` shape is the most explicit way to assert that the
//! documented constructor signatures are stable, and avoids ever
//! opening a real connection.

use workload::{Workload, WorkloadRepo, WorkloadUsecase, WorkloadView};

/// The crate-root imports compile. Touching the type tokens below is
/// enough to force a resolution error if any of the re-exports
/// regress.
#[test]
fn public_types_are_nameable_from_crate_root() {
    fn assert_view(_: WorkloadView) {}
    fn assert_workload(_: Workload) {}

    assert_view(WorkloadView {
        user_code: "u1".into(),
        user_name: "Alice".into(),
        mission_workload: 3,
        leader_workload: 1,
    });
    assert_workload(
        Workload::new("u1".to_string(), "Alice".to_string(), 3, 1).expect("valid workload"),
    );
}

/// `WorkloadRepo::new` accepts a `sqlx::PgPool` and returns a
/// `WorkloadRepo`. We hold the constructor as a function pointer so the
/// test never actually opens a connection.
#[test]
fn workload_repo_new_accepts_a_pg_pool() {
    let ctor: fn(sqlx::PgPool) -> WorkloadRepo = WorkloadRepo::new;
    let _ = ctor;
}

/// The dependency chain `WorkloadRepo::new(pool) ->
/// WorkloadUsecase::new(repo)` type-checks. `WorkloadRepo` is
/// `Send + Sync` (it carries only a `PgPool`), so it satisfies the
/// `WorkloadRepository` port the usecase is generic over.
#[test]
fn usecase_can_be_constructed_from_workload_repo() {
    fn assert_repo_is_repository<R: workload::WorkloadRepository>() {}
    assert_repo_is_repository::<WorkloadRepo>();

    fn assert_new_constructor<R: workload::WorkloadRepository>(_: fn(R) -> WorkloadUsecase<R>) {}
    assert_new_constructor::<WorkloadRepo>(WorkloadUsecase::new);
}
