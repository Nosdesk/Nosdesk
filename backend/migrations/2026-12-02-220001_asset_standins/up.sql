-- Stand-ins (location 1.2, P9): an asset, or an item described in a line,
-- standing in for another asset while it is away, at the original's place,
-- from a start to an end (#736).
--
-- A span is written and ended only by `repository::asset_standins`, through
-- the writers that already own each part: the stand-in moves through
-- `asset_places::move_asset` (reasons `standin_start` and `standin_end`,
-- naming the span in `asset_moves.standin_id`), its status through
-- `asset_lifecycle::transition`, a loan through `asset_loans`. The span
-- itself records only what joins them: which asset stood in for which,
-- where, from when to when, and what ending puts back.
--
-- A described item ("Rental from Videocraft, serial 88214") has no
-- `standin_asset_id`; its line is `standin_label`. A stand-in asset's label
-- is its name at the start, so a span still reads once the asset is gone.
-- `place_label` is the place's name path at the start ("Head office ›
-- Studio B"), names only, never an address, as a move's labels are.

CREATE TABLE public.asset_standins (
    id                       serial       PRIMARY KEY,
    workspace_id             integer      NOT NULL
                             DEFAULT (NULLIF(current_setting('app.workspace_id', true), ''))::integer
                             REFERENCES public.workspaces(id) ON DELETE CASCADE,
    -- The asset that is away.
    original_asset_id        integer      NOT NULL,
    -- The asset standing in for it; NULL for a described item, or once the
    -- stand-in asset is deleted.
    standin_asset_id         integer,
    standin_label            varchar(255) NOT NULL
                             CONSTRAINT asset_standins_label_check CHECK (btrim(standin_label) <> ''),
    -- Where it stands in: the original's place when the span started.
    site_id                  integer,
    location_id              integer,
    place_label              text,
    started_at               timestamptz  NOT NULL
                             CONSTRAINT asset_standins_started_at_check
                             CHECK (started_at >= '1900-01-01'),
    -- NULL while the stand-in is live.
    ended_at                 timestamptz,
    end_reason               varchar(24)
                             CONSTRAINT asset_standins_end_reason_check
                             CHECK (end_reason IN ('returned', 'became_replacement', 'cancelled')),
    -- What ending puts back: the stand-in's status before the start moved
    -- it into service, as `asset_loans.status_before`. NULL when the start
    -- left its status alone.
    standin_status_before    varchar(32),
    standin_status_id_before integer,
    -- The repair record that sent the original away, the job, and the loan
    -- when the stand-in also went to the original's holder.
    record_id                integer,
    ticket_id                integer,
    loan_id                  integer,
    notes                    text,
    source                   varchar(16)  NOT NULL DEFAULT 'manual'
                             CONSTRAINT asset_standins_source_check
                             CHECK (source IN ('manual', 'api', 'import', 'rule', 'transition')),
    started_by               uuid         REFERENCES public.users(uuid) ON DELETE SET NULL,
    ended_by                 uuid         REFERENCES public.users(uuid) ON DELETE SET NULL,
    recorded_at              timestamptz  NOT NULL DEFAULT now(),
    CONSTRAINT asset_standins_ended_check
        CHECK ((ended_at IS NULL) = (end_reason IS NULL)),
    CONSTRAINT asset_standins_span_check
        CHECK (ended_at IS NULL OR ended_at >= started_at),
    -- Nothing stands in for itself.
    CONSTRAINT asset_standins_not_itself_check
        CHECK (standin_asset_id IS NULL OR standin_asset_id <> original_asset_id),
    CONSTRAINT asset_standins_original_asset_id_fkey FOREIGN KEY (workspace_id, original_asset_id)
        REFERENCES public.assets (workspace_id, id) ON DELETE CASCADE,
    CONSTRAINT asset_standins_standin_asset_id_fkey FOREIGN KEY (workspace_id, standin_asset_id)
        REFERENCES public.assets (workspace_id, id) ON DELETE SET NULL (standin_asset_id),
    CONSTRAINT asset_standins_site_id_fkey FOREIGN KEY (workspace_id, site_id)
        REFERENCES public.sites (workspace_id, id) ON DELETE SET NULL (site_id),
    CONSTRAINT asset_standins_location_id_fkey FOREIGN KEY (workspace_id, location_id)
        REFERENCES public.site_locations (workspace_id, id) ON DELETE SET NULL (location_id),
    CONSTRAINT asset_standins_location_site_fkey FOREIGN KEY (workspace_id, site_id, location_id)
        REFERENCES public.site_locations (workspace_id, site_id, id)
        ON DELETE SET NULL (location_id),
    CONSTRAINT asset_standins_status_id_before_fkey
        FOREIGN KEY (workspace_id, standin_status_id_before)
        REFERENCES public.asset_statuses (workspace_id, id),
    CONSTRAINT asset_standins_status_before_category_fkey
        FOREIGN KEY (workspace_id, standin_status_before, standin_status_id_before)
        REFERENCES public.asset_statuses (workspace_id, category, id),
    CONSTRAINT asset_standins_record_id_fkey FOREIGN KEY (workspace_id, record_id)
        REFERENCES public.asset_records (workspace_id, id) ON DELETE SET NULL (record_id),
    CONSTRAINT asset_standins_ticket_id_fkey FOREIGN KEY (workspace_id, ticket_id)
        REFERENCES public.tickets (workspace_id, id) ON DELETE SET NULL (ticket_id),
    CONSTRAINT asset_standins_loan_id_fkey FOREIGN KEY (workspace_id, loan_id)
        REFERENCES public.asset_loans (workspace_id, id) ON DELETE SET NULL (loan_id)
);
ALTER TABLE public.asset_standins OWNER TO nosdesk_admin;
ALTER SEQUENCE public.asset_standins_id_seq OWNER TO nosdesk_admin;

CREATE UNIQUE INDEX asset_standins_workspace_id_id_key
    ON public.asset_standins (workspace_id, id);
-- One live stand-in per original, and one live span per stand-in asset.
CREATE UNIQUE INDEX asset_standins_live_original_key
    ON public.asset_standins (workspace_id, original_asset_id) WHERE ended_at IS NULL;
CREATE UNIQUE INDEX asset_standins_live_standin_key
    ON public.asset_standins (workspace_id, standin_asset_id)
    WHERE ended_at IS NULL AND standin_asset_id IS NOT NULL;
-- Each asset's spans, newest first: both assets' timelines.
CREATE INDEX asset_standins_original_idx
    ON public.asset_standins (workspace_id, original_asset_id, started_at DESC);
CREATE INDEX asset_standins_standin_idx
    ON public.asset_standins (workspace_id, standin_asset_id, started_at DESC)
    WHERE standin_asset_id IS NOT NULL;
-- A site's spans, for its timeline and "Stand-ins here".
CREATE INDEX asset_standins_site_idx
    ON public.asset_standins (workspace_id, site_id, started_at DESC) WHERE site_id IS NOT NULL;
CREATE INDEX asset_standins_location_idx
    ON public.asset_standins (workspace_id, location_id) WHERE location_id IS NOT NULL;
CREATE INDEX asset_standins_record_idx
    ON public.asset_standins (workspace_id, record_id) WHERE record_id IS NOT NULL;
CREATE INDEX asset_standins_ticket_idx
    ON public.asset_standins (workspace_id, ticket_id) WHERE ticket_id IS NOT NULL;
CREATE INDEX asset_standins_loan_idx
    ON public.asset_standins (workspace_id, loan_id) WHERE loan_id IS NOT NULL;
CREATE INDEX asset_standins_status_id_before_idx
    ON public.asset_standins (workspace_id, standin_status_id_before)
    WHERE standin_status_id_before IS NOT NULL;

ALTER TABLE public.asset_standins ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.asset_standins FORCE ROW LEVEL SECURITY;
CREATE POLICY asset_standins_workspace_isolation ON public.asset_standins
    USING (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer)
    WITH CHECK (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer);

-- A span is started once and ended once: the app role adds spans, writes
-- only their end and their notes, and removes one only as an admin's
-- correction, as with moves. Foreign-key actions still clear the place, link
-- and people columns, because they run as the owner.
GRANT SELECT, INSERT, DELETE ON TABLE public.asset_standins TO nosdesk_app;
GRANT UPDATE (ended_at, end_reason, ended_by, notes) ON TABLE public.asset_standins TO nosdesk_app;
GRANT USAGE, SELECT ON SEQUENCE public.asset_standins_id_seq TO nosdesk_app;

CREATE TRIGGER tr_audit_asset_standins AFTER INSERT OR DELETE OR UPDATE ON public.asset_standins
    FOR EACH ROW EXECUTE FUNCTION public.audit_log_trigger('id');

-- The stand-in span a move started or ended (P6 left the column without its
-- key). Stand-ins never point at moves, so the two tables form no cycle.
ALTER TABLE public.asset_moves
    ADD CONSTRAINT asset_moves_standin_id_fkey FOREIGN KEY (workspace_id, standin_id)
        REFERENCES public.asset_standins (workspace_id, id) ON DELETE SET NULL (standin_id);

-- `started_by` and `ended_by` name only people of the row's workspace.
SELECT public.address_install_contact_guards();
