ALTER TABLE public.bug_reports
    DROP CONSTRAINT bug_reports_user_uuid_fkey,
    ADD CONSTRAINT bug_reports_user_uuid_fkey FOREIGN KEY (user_uuid)
        REFERENCES public.users(uuid) ON DELETE SET NULL;

DELETE FROM public.data_class_column_entries
WHERE table_name = 'bug_reports'
  AND column_name IN ('kind', 'query', 'state', 'answer', 'link', 'release_version');
DROP INDEX IF EXISTS public.bug_reports_received_state_idx;
DROP INDEX IF EXISTS public.bug_reports_user_received_idx;
DELETE FROM public.bug_reports WHERE url IS NULL;
ALTER TABLE public.bug_reports
    DROP CONSTRAINT IF EXISTS bug_reports_kind_check,
    DROP CONSTRAINT IF EXISTS bug_reports_state_check,
    DROP CONSTRAINT IF EXISTS bug_reports_context_problem_only,
    DROP CONSTRAINT IF EXISTS bug_reports_answer_state,
    DROP CONSTRAINT IF EXISTS bug_reports_answered_at,
    DROP CONSTRAINT IF EXISTS bug_reports_release_state,
    DROP CONSTRAINT IF EXISTS bug_reports_query_size,
    DROP CONSTRAINT IF EXISTS bug_reports_answer_size,
    DROP CONSTRAINT IF EXISTS bug_reports_link_size,
    DROP CONSTRAINT IF EXISTS bug_reports_release_size,
    DROP COLUMN IF EXISTS kind,
    DROP COLUMN IF EXISTS query,
    DROP COLUMN IF EXISTS state,
    DROP COLUMN IF EXISTS state_changed_at,
    DROP COLUMN IF EXISTS answer,
    DROP COLUMN IF EXISTS answered_at,
    DROP COLUMN IF EXISTS link,
    DROP COLUMN IF EXISTS release_version,
    ALTER COLUMN url SET NOT NULL;
