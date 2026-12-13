-- Feedback: one table for a problem report, a feature request and a request
-- for help, each with a state and an answer.
--
-- `bug_reports` keeps its name. A row's `kind` says what it is; only a
-- problem carries the page, recent steps, user agent and viewport it was sent
-- from. `state` starts at `received` and moves only when someone sets it: a
-- person reading the request sets `seen`, an answer sets one of the answered
-- states. `release_version` names the release a `planned` or `shipped` request is in.

ALTER TABLE public.bug_reports
    ALTER COLUMN url DROP NOT NULL,
    ADD COLUMN kind text NOT NULL DEFAULT 'problem',
    ADD COLUMN query text,
    ADD COLUMN state text NOT NULL DEFAULT 'received',
    ADD COLUMN state_changed_at timestamp with time zone,
    ADD COLUMN answer text,
    ADD COLUMN answered_at timestamp with time zone,
    ADD COLUMN link text,
    ADD COLUMN release_version text;

ALTER TABLE public.bug_reports
    ADD CONSTRAINT bug_reports_kind_check
        CHECK (kind IN ('problem', 'feature', 'help')),
    ADD CONSTRAINT bug_reports_state_check
        CHECK (state IN ('received', 'seen', 'answered', 'planned', 'shipped', 'declined')),
    -- The page and the steps before it belong to a problem, and a problem
    -- always has its page.
    ADD CONSTRAINT bug_reports_context_problem_only CHECK (
        (kind = 'problem' AND url IS NOT NULL)
        OR (kind <> 'problem' AND url IS NULL AND breadcrumbs = '[]'::jsonb
            AND user_agent IS NULL AND viewport IS NULL)
    ),
    -- An answer comes with a state that says the request was answered.
    ADD CONSTRAINT bug_reports_answer_state CHECK (
        answer IS NULL OR state IN ('answered', 'planned', 'shipped', 'declined')
    ),
    ADD CONSTRAINT bug_reports_answered_at CHECK ((answer IS NULL) = (answered_at IS NULL)),
    ADD CONSTRAINT bug_reports_release_state CHECK (
        release_version IS NULL OR state IN ('planned', 'shipped')
    ),
    ADD CONSTRAINT bug_reports_query_size CHECK (octet_length(query) <= 1024),
    ADD CONSTRAINT bug_reports_answer_size CHECK (octet_length(answer) <= 16384),
    ADD CONSTRAINT bug_reports_link_size CHECK (octet_length(link) <= 2048),
    ADD CONSTRAINT bug_reports_release_size CHECK (octet_length(release_version) <= 64);

-- A person's own requests, newest first.
CREATE INDEX bug_reports_user_received_idx ON public.bug_reports (user_uuid, received_at DESC)
    WHERE user_uuid IS NOT NULL;
-- The operator list of requests nobody has read yet.
CREATE INDEX bug_reports_received_state_idx ON public.bug_reports (received_at DESC)
    WHERE state = 'received';

-- What the new text columns hold. What the person searched for is a trace of
-- them, like any search; the rest is what was said.
INSERT INTO public.data_class_column_entries (table_name, column_name, class) VALUES
    ('bug_reports', 'kind', 'content'),
    ('bug_reports', 'query', 'trace'),
    ('bug_reports', 'state', 'content'),
    ('bug_reports', 'answer', 'content'),
    ('bug_reports', 'link', 'content'),
    ('bug_reports', 'release_version', 'content');

-- A request is a trace of the person who sent it, and its answer quotes it:
-- it goes with them when their account is purged, as an erasure deletes it.
ALTER TABLE public.bug_reports
    DROP CONSTRAINT bug_reports_user_uuid_fkey,
    ADD CONSTRAINT bug_reports_user_uuid_fkey FOREIGN KEY (user_uuid)
        REFERENCES public.users(uuid) ON DELETE CASCADE;
