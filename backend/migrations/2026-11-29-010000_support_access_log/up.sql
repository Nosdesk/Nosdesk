-- Support access log (docs/plans/support-access.md §4, §7): one row for every
-- call Nosdesk support makes into the workspace under a customer grant,
-- written by the support_auth middleware before the handler runs. The
-- control plane holds the grant; this is the customer's own record of what was
-- asked for, from a claim the product verified.
--
-- Insert-only. The runtime role gets SELECT and INSERT and nothing else, and
-- triggers refuse UPDATE, DELETE and TRUNCATE for every role. The one
-- exception is the workspace's own hard delete: the cascade removes the rows
-- after the workspace row is gone, and the trigger lets exactly that through.
-- An instance restore loads with session_replication_role = replica, which
-- these triggers, like every ordinary trigger, leave alone.
--
-- The database writes `at` and `seq` itself, so no row can be backdated or
-- numbered out of turn. `seq` numbers the workspace's rows from 1 and is the
-- id the log is read and paged by; the global `id` never leaves the product.
-- Labels are checked here, so a row only ever holds what the gate writes.
--
-- Not workspace content: the workspace archive leaves it out (class
-- Excluded), so an export doesn't carry it, an import doesn't load or clear
-- it, and a reset keeps it.
--
-- `cp_operator_id` is the control plane's operator id. It never names a
-- product user, so it never goes in a column that means one.

CREATE TABLE public.support_access_log (
    id             bigserial    PRIMARY KEY,
    workspace_id   integer      NOT NULL
                   DEFAULT (NULLIF(current_setting('app.workspace_id', true), ''))::integer
                   REFERENCES public.workspaces (id) ON DELETE CASCADE,
    seq            bigint       NOT NULL,
    at             timestamptz  NOT NULL DEFAULT now(),
    grant_id       uuid         NOT NULL,
    session_id     uuid,
    origin         varchar(16)  NOT NULL CHECK (origin IN ('granted', 'break_glass')),
    cp_operator_id uuid         NOT NULL,
    operator_label varchar(128) NOT NULL
                   CHECK (length(operator_label) > 0 AND operator_label !~ '[[:cntrl:]]'),
    channel        varchar(16)  NOT NULL CHECK (channel IN ('console', 'mcp')),
    class          varchar(16)  NOT NULL CHECK (class IN ('read', 'read_text', 'change')),
    tool           varchar(64)  NOT NULL
                   CHECK (tool ~ '^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)*$'),
    target_kind    varchar(32)  NOT NULL CHECK (target_kind ~ '^[a-z][a-z0-9_]*$'),
    target_id      varchar(128) CHECK (target_id !~ '[[:cntrl:]]'),
    page_size      integer      CHECK (page_size BETWEEN 1 AND 200),
    text_included  boolean      NOT NULL DEFAULT false,
    reason         varchar(500) NOT NULL CHECK (reason !~ '[[:cntrl:]]'),
    -- The control plane's request id from the token. Unique per workspace,
    -- so a token replayed within its minute fails at this insert and the
    -- call it carried fails with it.
    cp_request_id  uuid         NOT NULL,
    CONSTRAINT support_access_log_request_unique UNIQUE (workspace_id, cp_request_id),
    CONSTRAINT support_access_log_seq_unique UNIQUE (workspace_id, seq)
);

ALTER TABLE public.support_access_log OWNER TO nosdesk_admin;
ALTER SEQUENCE public.support_access_log_id_seq OWNER TO nosdesk_admin;

-- The unique (workspace_id, seq) index serves the newest-first read.
CREATE INDEX support_access_log_grant_idx
    ON public.support_access_log (workspace_id, grant_id, seq DESC);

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

-- TG_OP is TRUNCATE here, so the function refuses it.
CREATE TRIGGER support_access_log_no_truncate
    BEFORE TRUNCATE ON public.support_access_log
    FOR EACH STATEMENT EXECUTE FUNCTION public.support_access_log_immutable();

-- The database's time and the workspace's next number, whatever the insert
-- supplied. The per-workspace lock orders concurrent inserts, so numbers are
-- never reused; it lasts only the gate's own short transaction.
CREATE FUNCTION public.support_access_log_stamp() RETURNS trigger
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path = public, pg_temp
    AS $$
BEGIN
    NEW.at := now();
    PERFORM pg_advisory_xact_lock(
        hashtextextended('support_access_log:' || NEW.workspace_id::text, 0));
    SELECT COALESCE(max(l.seq), 0) + 1 INTO NEW.seq
      FROM public.support_access_log l
     WHERE l.workspace_id = NEW.workspace_id;
    RETURN NEW;
END;
$$;
ALTER FUNCTION public.support_access_log_stamp() OWNER TO nosdesk_admin;

CREATE TRIGGER support_access_log_stamp
    BEFORE INSERT ON public.support_access_log
    FOR EACH ROW EXECUTE FUNCTION public.support_access_log_stamp();
