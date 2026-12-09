-- Adds the `reference` flag to crf_forms. A form with `reference` set
-- is a reference form: reference material offered to the user or AI
-- when mapping CRF contents onto SDTM. Defaults to FALSE so every
-- pre-existing row counts as not-yet-a-reference form. Idempotent so
-- re-runs on a partially-migrated database are safe.
ALTER TABLE crf_forms
    ADD COLUMN IF NOT EXISTS reference BOOLEAN NOT NULL DEFAULT FALSE;
