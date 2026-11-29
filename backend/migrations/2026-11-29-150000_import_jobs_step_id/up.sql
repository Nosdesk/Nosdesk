-- Which run of a background step a job's status belongs to. Each helpdesk
-- step (survey, check, run, removal) mints a new id when it starts; its
-- beats, its result and a cancel all name it, so a step that outlived a
-- cancel or a stall can never mark, finish or cancel the step that came
-- after it. NULL while no step runs.
ALTER TABLE public.import_jobs ADD COLUMN step_id uuid;
