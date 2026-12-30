# workload crate

Workspace library providing the workload of every user in the system:
the **mission workload** — the CRF forms a user is waiting on — and the
**leader workload** — the projects a user leads.

> See [docs/guidelines/lib-crate-development.md](../../docs/guidelines/lib-crate-development.md)
> for the cross-cutting conventions this crate follows (workspace
> deps, no `mod.rs`, ports-and-adapters layering, ignored live-DB
> tests, etc.).

## Layout

```text
src/
  domain/                       # Workload, the repository port, errors
  usecase/                      # WorkloadUsecase, the view, errors
  adapter/                      # persistence adapters
    persistence/
      postgres/                 # SQLx-backed WorkloadRepo, WorkloadCountRow
```

The crate root re-exports the public surface (`Workload`,
`WorkloadCount`, `WorkloadRepository`, `WorkloadRepo`, `WorkloadUsecase`,
`WorkloadView`, `DomainError`, `UsecaseError`) so consumers can
`use workload::...` without reaching into the sub-modules.

## This crate owns no tables

The workload is a read across four aggregates: the people (the `user`
crate), the missions and their assignees (the `mission` crate), the CRF
versions and forms (the `crf` crate), and the projects and their teams
(the `project` crate). No crate may read another's tables, so the read
belongs in a crate of its own.

That makes this the one crate in the workspace that reads schemas it
does not own, and it is the reason the crate ships **no migrations**:
there is no table here to define. The decision, and what it costs, is
recorded in the decision record that goes with it.

## The counting rules

* **Mission workload** — one unit for each pending **CRF form**: a form
  of the project's **active CRF version** whose **approval** is false,
  where the form is named by the code of a CRF **mission** the user is
  assigned to. A mission and a form are the same piece of work when the
  mission's code is the form's code inside one project — that link is a
  naming convention, not a foreign key. A mission the user holds as
  both the dev and the QC is one unit, not two. Only CRF missions are
  counted; the other five mission kinds are counted in a later feature.
* **Leader workload** — one unit for each project whose **project
  team** the user leads, in either the project team or the unblinded
  team. Leading both teams of one project is one project.
* A **soft-deleted** project, and a mission in one, count nothing. A
  **deactivated** user counts nothing.
* A user with no unit in either kind is not in the answer.

## Database setup

This crate ships no migration of its own, but it reads tables that other
crates' migrations define. Apply those before pointing `WorkloadRepo`
at the database:

```bash
sqlx migrate run --source lib/crates/user/migrations
sqlx migrate run --source lib/crates/mission/migrations
sqlx migrate run --source lib/crates/crf/migrations
sqlx migrate run --source lib/crates/project/migrations
```

Once the migrations are applied, construct the repository and usecase
from a `sqlx::PgPool`:

```rust
use workload::{WorkloadRepo, WorkloadUsecase};

let workload_repo = WorkloadRepo::new(pool);
let workload_usecase = WorkloadUsecase::new(workload_repo);
```

The `workload` crate does not run migrations at runtime; a deployment
step is required.

## Integration tests

The crate ships live-database integration tests at
[`tests/integration_persistence.rs`](tests/integration_persistence.rs).
They connect to PostgreSQL, apply the migrations of the four crates
whose tables the workload reads, and exercise both counts against real
fixtures. They are `#[ignore]`-gated so the default
`cargo test -p workload` run stays green without a database.

Run them against a local PostgreSQL with:

```bash
# .env at the workspace root is sourced automatically by the tests
# via dotenvy; AEGIS_TEST_DATABASE_URL must point at a reachable server.
cargo test -p workload -- --ignored --test-threads=1
```
