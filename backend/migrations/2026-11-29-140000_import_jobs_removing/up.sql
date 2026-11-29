-- "Remove this import" runs in the background, in batches, like a check or a
-- commit: while it runs its job is `removing`, so the workspace's one active
-- helpdesk step (survey, check, run or removal) can be told apart.
ALTER TABLE public.import_jobs DROP CONSTRAINT import_jobs_status_check;
ALTER TABLE public.import_jobs ADD CONSTRAINT import_jobs_status_check
    CHECK (status IN ('parsed', 'checking', 'dry_run_done', 'committing', 'removing', 'done', 'failed'));

DROP INDEX IF EXISTS public.idx_import_jobs_status;
CREATE INDEX idx_import_jobs_status ON public.import_jobs USING btree (status)
    WHERE status IN ('parsed', 'checking', 'dry_run_done', 'committing', 'removing');
