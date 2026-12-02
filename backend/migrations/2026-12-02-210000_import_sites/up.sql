-- Sites import (location 1.2, P13): sites and the locations inside them
-- from a spreadsheet, as their own import type. Its saved matches (a
-- status spelled "Open") are kept per type like the others.
ALTER TABLE public.import_jobs DROP CONSTRAINT import_jobs_job_type_check;
ALTER TABLE public.import_jobs ADD CONSTRAINT import_jobs_job_type_check
    CHECK (job_type IN ('assets', 'users', 'tickets', 'documentation', 'asset_records', 'helpdesk', 'sites'));

ALTER TABLE public.import_value_answers DROP CONSTRAINT import_value_answers_job_type_check;
ALTER TABLE public.import_value_answers ADD CONSTRAINT import_value_answers_job_type_check
    CHECK (job_type IN ('assets', 'users', 'tickets', 'asset_records', 'sites'));
