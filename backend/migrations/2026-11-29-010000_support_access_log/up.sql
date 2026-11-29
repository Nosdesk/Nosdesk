-- Support access log (docs/plans/support-access.md §4, §7): one row for every
-- call Nosdesk support makes into the workspace under a customer grant,
-- written by the support_auth middleware before the handler runs. The
-- control plane holds the grant; this is the customer's own record of what was
-- asked for, from a claim the product verified.
--
-- Insert-only. The runtime role gets SELECT and INSERT and nothing else, and a
-- trigger refuses UPDATE and DELETE for every role. The one exception is the
-- workspace's own hard delete: the cascade removes the rows after the
-- workspace row is gone, and the trigger lets exactly that through.
--
-- `cp_operator_id` is the control plane's operator id. It never names a
-- product user, so it never goes in a column that means one.

CREATE TABLE public.support_access_log (
    id             bigserial    PRIMARY KEY,
    workspace_id   integer      NOT NULL
                   DEFAULT (NULLIF(current_setting('app.workspace_id', true), ''))::integer
                   REFERENCES public.workspaces (id) ON DELETE CASCADE,
    at             timestamptz  NOT NULL DEFAULT now(),
    grant_id       uuid         NOT NULL,
    session_id     uuid,
    origin         varchar(16)  NOT NULL CHECK (origin IN ('granted', 'break_glass')),
    cp_operator_id uuid         NOT NULL,
    operator_label varchar(128) NOT NULL,
    channel        varchar(16)  NOT NULL CHECK (channel IN ('console', 'mcp')),
    class          varchar(16)  NOT NULL CHECK (class IN ('read', 'read_text', 'change')),
    tool           varchar(64)  NOT NULL,
    target_kind    varchar(32)  NOT NULL,
    target_id      text,
    page_size      integer,
    text_included  boolean      NOT NULL DEFAULT false,
    reason         text         NOT NULL,
    -- The control plane's request id from the token. Unique per workspace,
    -- so a token replayed within its minute fails at this insert and the
    -- call it carried fails with it.
    cp_request_id  uuid         NOT NULL,
    CONSTRAINT support_access_log_request_unique UNIQUE (workspace_id, cp_request_id)
);

ALTER TABLE public.support_access_log OWNER TO nosdesk_admin;
ALTER SEQUENCE public.support_access_log_id_seq OWNER TO nosdesk_admin;

CREATE INDEX support_access_log_workspace_id_idx
    ON public.support_access_log (workspace_id, id DESC);
CREATE INDEX support_access_log_grant_idx
    ON public.support_access_log (workspace_id, grant_id, id DESC);

ALTER TABLE public.support_access_log ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.support_access_log FORCE ROW LEVEL SECURITY;
CREATE POLICY support_access_log_workspace_isolation ON public.support_access_log
    USING (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer)
    WITH CHECK (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer);

GRANT SELECT, INSERT ON TABLE public.support_access_log TO nosdesk_app;
GRANT USAGE ON SEQUENCE public.support_access_log_id_seq TO nosdesk_app;

-- Refuse every UPDATE, and every DELETE but the workspace cascade. SECURITY
-- DEFINER so the workspace lookup sees the row whatever the caller's role and
-- pin; on the cascade the workspace row is already deleted.
CREATE FUNCTION public.support_access_log_immutable() RETURNS trigger
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path = public, pg_temp
    AS $$
BEGIN
    IF TG_OP = 'DELETE'
       AND NOT EXISTS (SELECT 1 FROM public.workspaces w WHERE w.id = OLD.workspace_id) THEN
        RETURN OLD;
    END IF;
    RAISE EXCEPTION 'support_access_log is append-only'
        USING ERRCODE = 'insufficient_privilege';
END;
$$;
ALTER FUNCTION public.support_access_log_immutable() OWNER TO nosdesk_admin;

CREATE TRIGGER support_access_log_immutable
    BEFORE UPDATE OR DELETE ON public.support_access_log
    FOR EACH ROW EXECUTE FUNCTION public.support_access_log_immutable();
