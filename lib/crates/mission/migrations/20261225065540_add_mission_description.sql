-- 20261225065540_add_mission_description.sql
--
-- A mission may say what it is for. The column is nullable because a
-- mission with no description is a normal mission, not an edge case:
-- a mission created before this column existed carries none, and a
-- mission whose caller had nothing to say carries none.
--
--   * `mission_description`
--       optional free text saying what the mission is for. The
--       constraint refuses a blank one: a description that is present
--       must say something, so that "no description" and "an empty
--       description" stay distinguishable. The domain and the usecase
--       are the source of truth; the constraint is belt-and-braces
--       against a write made outside the application.
--
-- The column is added to the existing table rather than created
-- afresh: the missions table is owned by this crate's first migration,
-- and a column is a change to a table, not a new table.

ALTER TABLE missions
    ADD COLUMN mission_description TEXT;

ALTER TABLE missions
    ADD CONSTRAINT missions_description_nonempty
        CHECK (mission_description IS NULL OR length(btrim(mission_description)) > 0);
