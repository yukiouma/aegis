-- 20261230115430_rename_the_sdtm_assignment_agent_mission.sql
--
-- The assignment is the work of changing who is on a project's
-- missions, and it is named by the kind of missions it covers — so its
-- code is a mission kind's written name. The mission kind split SDTM
-- into a specification and a programming job, so the assignment about
-- a project's SDTM specification missions is now recorded under
-- 'sdtm_spec': the same group of missions, under the name that group
-- now has.
--
-- The rewrite leaves an assignment alone when the project already has
-- one under the new name. The desktop writes the name, and a project
-- that has already been given an assignment under it keeps that one;
-- the old row is left where it is rather than being made to fail
-- against the unique key.

UPDATE agent_missions
    SET mission_code = 'sdtm_spec'
    WHERE mission_kind = 'assignment'
      AND mission_code = 'sdtm'
      AND NOT EXISTS (
          SELECT 1
          FROM agent_missions AS taken
          WHERE taken.project_code = agent_missions.project_code
            AND taken.mission_kind = 'assignment'
            AND taken.mission_code = 'sdtm_spec'
      );
