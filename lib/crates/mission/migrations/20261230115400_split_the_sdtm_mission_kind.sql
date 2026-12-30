-- 20261230115400_split_the_sdtm_mission_kind.sql
--
-- A mission says which kind of work it stands for, and SDTM work comes
-- in two halves: writing the specification and writing the programs
-- that follow it. The people on them are different people, so the
-- mission kind splits, the way the agent mission kind already has.
-- There is no plain 'sdtm' mission any more.
--
-- The check constraint is written again here rather than edited into
-- the migration that created the table. The migration tool checksums
-- every applied migration and refuses one whose checksum has changed,
-- so a table that was created before this one has to be altered rather
-- than rewritten.
--
-- The rows that said 'sdtm' were specification work: the mission for a
-- project SDTM domain is that domain's specification, the authoring of
-- its variables and its conversion rules. They become 'sdtm_spec'.
--
-- The constraint is dropped first, because a row cannot be given a
-- value the column does not yet allow.

ALTER TABLE missions
    DROP CONSTRAINT missions_kind_check;

UPDATE missions
    SET mission_kind = 'sdtm_spec'
    WHERE mission_kind = 'sdtm';

ALTER TABLE missions
    ADD CONSTRAINT missions_kind_check
    CHECK (mission_kind IN (
        'crf',
        'sdtm_spec',
        'sdtm_programming',
        'adam',
        'tfl'
    ));
