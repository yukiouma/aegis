-- 20261224091500_add_the_assignment_agent_mission_kind.sql
--
-- The seventh kind: the work of editing who is assigned to the missions
-- of one kind in a project.
--
-- The check that holds the kinds is widened rather than the table that
-- declared it. The migration that created `agent_missions` has already
-- been applied, and a migration that has been applied is not edited.

ALTER TABLE agent_missions DROP CONSTRAINT agent_missions_kind_check;

ALTER TABLE agent_missions ADD CONSTRAINT agent_missions_kind_check
    CHECK (mission_kind IN (
        'crf',
        'sdtm_spec',
        'sdtm_programming',
        'adam_spec',
        'adam_programming',
        'tfl',
        'assignment'
    ));
