-- Adds the `active` flag to crf_versions.
--
-- A version is active when it is the one whose CRF design is in
-- force for its project. At most one version in a project may be
-- active, and a project may have none.
--
-- The flag is a switch, not a free-standing flag: the application
-- deactivates the project's other active version before setting a
-- new one, inside one transaction. The partial unique index is the
-- database-level backstop for that rule.
--
-- The index is scoped by `project_code` because crf_versions is
-- scoped by project code rather than by a project surrogate id.
--
-- Defaults to FALSE so every pre-existing row counts as not yet
-- in force. Idempotent so re-runs on a partially-migrated database
-- are safe.

ALTER TABLE crf_versions
    ADD COLUMN IF NOT EXISTS active BOOLEAN NOT NULL DEFAULT FALSE;

CREATE UNIQUE INDEX IF NOT EXISTS crf_versions_one_active_per_project
    ON crf_versions (project_code) WHERE active;
