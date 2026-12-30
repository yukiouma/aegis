-- 20261230115500_split_the_adam_mission_kind.sql
--
-- ADaM splits the way SDTM did: writing a specification and writing
-- the programs that follow it are different work, and the people on
-- them are different people, so the mission kind splits. There is no
-- plain 'adam' mission any more.
--
-- The check constraint is written again here rather than edited into
-- the migration that created the table. The migration tool checksums
-- every applied migration and refuses one whose checksum has changed,
-- so a table that was created before this one has to be altered rather
-- than rewritten.
--
-- The rows that said 'adam' were specification work, the same as the
-- SDTM rows were: a mission names the authoring of its variables and
-- its conversion rules. They become 'adam_spec'.
--
-- The constraint is dropped first, because a row cannot be given a
-- value the column does not yet allow.

ALTER TABLE missions
    DROP CONSTRAINT missions_kind_check;

UPDATE missions
    SET mission_kind = 'adam_spec'
    WHERE mission_kind = 'adam';

ALTER TABLE missions
    ADD CONSTRAINT missions_kind_check
    CHECK (mission_kind IN (
        'crf',
        'sdtm_spec',
        'sdtm_programming',
        'adam_spec',
        'adam_programming',
        'tfl'
    ));
