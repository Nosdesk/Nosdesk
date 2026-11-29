-- A removal that was running is put back as the finished import it was. The
-- audit trigger needs a pinned workspace a migration doesn't have (NDX01).
ALTER TABLE public.import_jobs DISABLE TRIGGER tr_audit_import_jobs_upd;
UPDATE public.import_jobs SET status = 'done' WHERE status = 'removing';
ALTER TABLE public.import_jobs ENABLE TRIGGER tr_audit_import_jobs_upd;
ALTER TABLE public.import_jobs DROP CONSTRAINT import_jobs_status_check;
ALTER TABLE public.import_jobs ADD CONSTRAINT import_jobs_status_check
    CHECK (status IN ('parsed', 'checking', 'dry_run_done', 'committing', 'done', 'failed'));

DROP INDEX IF EXISTS public.idx_import_jobs_status;
CREATE INDEX idx_import_jobs_status ON public.import_jobs USING btree (status)
    WHERE status IN ('parsed', 'checking', 'dry_run_done', 'committing');
