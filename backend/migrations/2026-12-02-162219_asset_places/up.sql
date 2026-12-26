-- Asset places (location 1.2, P6): where an asset is, where it usually
-- lives, and every move between places as an append-only ledger.
--
-- `asset_moves` records each placement with a date that may be backdated.
-- `assets.site_id` and `location_id` are its cache, as `assets.status`
-- caches the lifecycle: the `to` of the latest move. `home_site_id` and
-- `home_location_id` are the usual place: the `to` of the latest move that
-- set it. `repository::asset_places` is the only writer of all four and of
-- the ledger (tests/it/asset_place_write_lint.rs).
--
-- `assets.location`, the free text, stays as it is: imports, filters and the
-- location suggestions read it, and the asset page shows it as a note.
--
-- A move names places by id and by a names-only path (`from_label`,
-- `to_label`), never an address, so the ledger, its sync rows and the audit
-- log carry nothing personal.
--
-- Records take the place the ledger gives for the day of the work
-- (`asset_records.site_id`, `location_id`), with `snapshot_source` =
-- 'history' where nothing else knew where the asset was.
--
-- Each place column has its two-column key, which the workspace archive
-- follows, and a location its three-column key, which keeps it inside the
-- site. There is no "a location needs its site" CHECK: deleting a site sets
-- the site column NULL before its locations' deletes reach the location
-- column, and the CHECK would refuse the row in between. The repository
-- never writes a location without its site.

-- ---------------------------------------------------------------------------
-- Where an asset is, and where it usually lives
-- ---------------------------------------------------------------------------

-- Nullable columns rewrite no rows, so the assets audit trigger doesn't fire.
ALTER TABLE public.assets
    ADD COLUMN site_id integer,
    ADD COLUMN location_id integer,
    ADD COLUMN home_site_id integer,
    ADD COLUMN home_location_id integer;

ALTER TABLE public.assets
    ADD CONSTRAINT assets_site_id_fkey FOREIGN KEY (workspace_id, site_id)
        REFERENCES public.sites (workspace_id, id) ON DELETE SET NULL (site_id),
    ADD CONSTRAINT assets_location_id_fkey FOREIGN KEY (workspace_id, location_id)
        REFERENCES public.site_locations (workspace_id, id) ON DELETE SET NULL (location_id),
    ADD CONSTRAINT assets_location_site_fkey FOREIGN KEY (workspace_id, site_id, location_id)
        REFERENCES public.site_locations (workspace_id, site_id, id) ON DELETE SET NULL (location_id),
    ADD CONSTRAINT assets_home_site_id_fkey FOREIGN KEY (workspace_id, home_site_id)
        REFERENCES public.sites (workspace_id, id) ON DELETE SET NULL (home_site_id),
    ADD CONSTRAINT assets_home_location_id_fkey FOREIGN KEY (workspace_id, home_location_id)
        REFERENCES public.site_locations (workspace_id, id) ON DELETE SET NULL (home_location_id),
    ADD CONSTRAINT assets_home_location_site_fkey
        FOREIGN KEY (workspace_id, home_site_id, home_location_id)
        REFERENCES public.site_locations (workspace_id, site_id, id)
        ON DELETE SET NULL (home_location_id);

-- "Assets here" for a site or a location, and the keys' deletes.
CREATE INDEX assets_site_idx
    ON public.assets (workspace_id, site_id) WHERE site_id IS NOT NULL;
CREATE INDEX assets_location_idx
    ON public.assets (workspace_id, location_id) WHERE location_id IS NOT NULL;
CREATE INDEX assets_home_site_idx
    ON public.assets (workspace_id, home_site_id) WHERE home_site_id IS NOT NULL;
CREATE INDEX assets_home_location_idx
    ON public.assets (workspace_id, home_location_id) WHERE home_location_id IS NOT NULL;

-- A move may name the loan it went out on.
CREATE UNIQUE INDEX asset_loans_workspace_id_id_key ON public.asset_loans (workspace_id, id);

-- ---------------------------------------------------------------------------
-- The move ledger
-- ---------------------------------------------------------------------------

CREATE TABLE public.asset_moves (
    id               serial       PRIMARY KEY,
    workspace_id     integer      NOT NULL
                     DEFAULT (NULLIF(current_setting('app.workspace_id', true), ''))::integer
                     REFERENCES public.workspaces(id) ON DELETE CASCADE,
    asset_id         integer      NOT NULL,
    -- Where the asset was at `occurred_at` by the ledger when the move was
    -- written. A move backdated before this one later leaves it as written.
    from_site_id     integer,
    from_location_id integer,
    -- All NULL: no recorded place.
    to_site_id       integer,
    to_location_id   integer,
    -- The places' name paths when the move was written ("Head office ›
    -- Studio B"), so a renamed or deleted place still reads. Names only,
    -- never an address.
    from_label       text,
    to_label         text,
    -- When the asset moved. Backdatable to 1900; never more than a day
    -- ahead, which the repository checks.
    occurred_at      timestamptz  NOT NULL
                     CONSTRAINT asset_moves_occurred_at_check CHECK (occurred_at >= '1900-01-01'),
    -- The move also makes `to` the asset's usual place.
    sets_home        boolean      NOT NULL DEFAULT false,
    reason           varchar(16)  NOT NULL
                     CONSTRAINT asset_moves_reason_check
                     CHECK (reason IN ('move', 'standin_start', 'standin_end', 'replacement',
                                       'repair', 'import', 'from_text')),
    -- The stand-in span the move started or ended. Its key arrives with
    -- `asset_standins` (P9).
    standin_id       integer,
    ticket_id        integer,
    record_id        integer,
    loan_id          integer,
    -- The one column the app may edit.
    note             text,
    source           varchar(16)  NOT NULL DEFAULT 'manual'
                     CONSTRAINT asset_moves_source_check
                     CHECK (source IN ('manual', 'api', 'import', 'rule', 'transition')),
    -- The CSV import that wrote the move, for Remove. No foreign key: import
    -- jobs never move between workspaces.
    import_job_id    uuid,
    rule_id          integer,
    recorded_at      timestamptz  NOT NULL DEFAULT now(),
    recorded_by      uuid         REFERENCES public.users(uuid) ON DELETE SET NULL,
    CONSTRAINT asset_moves_asset_id_fkey FOREIGN KEY (workspace_id, asset_id)
        REFERENCES public.assets (workspace_id, id) ON DELETE CASCADE,
    CONSTRAINT asset_moves_from_site_id_fkey FOREIGN KEY (workspace_id, from_site_id)
        REFERENCES public.sites (workspace_id, id) ON DELETE SET NULL (from_site_id),
    CONSTRAINT asset_moves_from_location_id_fkey FOREIGN KEY (workspace_id, from_location_id)
        REFERENCES public.site_locations (workspace_id, id) ON DELETE SET NULL (from_location_id),
    CONSTRAINT asset_moves_from_location_site_fkey
        FOREIGN KEY (workspace_id, from_site_id, from_location_id)
        REFERENCES public.site_locations (workspace_id, site_id, id)
        ON DELETE SET NULL (from_location_id),
    CONSTRAINT asset_moves_to_site_id_fkey FOREIGN KEY (workspace_id, to_site_id)
        REFERENCES public.sites (workspace_id, id) ON DELETE SET NULL (to_site_id),
    CONSTRAINT asset_moves_to_location_id_fkey FOREIGN KEY (workspace_id, to_location_id)
        REFERENCES public.site_locations (workspace_id, id) ON DELETE SET NULL (to_location_id),
    CONSTRAINT asset_moves_to_location_site_fkey
        FOREIGN KEY (workspace_id, to_site_id, to_location_id)
        REFERENCES public.site_locations (workspace_id, site_id, id)
        ON DELETE SET NULL (to_location_id),
    CONSTRAINT asset_moves_ticket_id_fkey FOREIGN KEY (workspace_id, ticket_id)
        REFERENCES public.tickets (workspace_id, id) ON DELETE SET NULL (ticket_id),
    CONSTRAINT asset_moves_record_id_fkey FOREIGN KEY (workspace_id, record_id)
        REFERENCES public.asset_records (workspace_id, id) ON DELETE SET NULL (record_id),
    CONSTRAINT asset_moves_loan_id_fkey FOREIGN KEY (workspace_id, loan_id)
        REFERENCES public.asset_loans (workspace_id, id) ON DELETE SET NULL (loan_id),
    CONSTRAINT asset_moves_rule_id_fkey FOREIGN KEY (workspace_id, rule_id)
        REFERENCES public.rules (workspace_id, id) ON DELETE SET NULL (rule_id)
);
ALTER TABLE public.asset_moves OWNER TO nosdesk_admin;
ALTER SEQUENCE public.asset_moves_id_seq OWNER TO nosdesk_admin;

CREATE UNIQUE INDEX asset_moves_workspace_id_id_key ON public.asset_moves (workspace_id, id);
-- An asset's moves, newest first: its timeline and the place at a moment.
CREATE INDEX asset_moves_asset_idx
    ON public.asset_moves (workspace_id, asset_id, occurred_at DESC, id DESC);
-- A site's moves in and out, for its timeline.
CREATE INDEX asset_moves_to_site_idx
    ON public.asset_moves (workspace_id, to_site_id, occurred_at DESC) WHERE to_site_id IS NOT NULL;
CREATE INDEX asset_moves_from_site_idx
    ON public.asset_moves (workspace_id, from_site_id, occurred_at DESC)
    WHERE from_site_id IS NOT NULL;
CREATE INDEX asset_moves_to_location_idx
    ON public.asset_moves (workspace_id, to_location_id) WHERE to_location_id IS NOT NULL;
CREATE INDEX asset_moves_from_location_idx
    ON public.asset_moves (workspace_id, from_location_id) WHERE from_location_id IS NOT NULL;
CREATE INDEX asset_moves_standin_idx
    ON public.asset_moves (workspace_id, standin_id) WHERE standin_id IS NOT NULL;
CREATE INDEX asset_moves_import_job_idx
    ON public.asset_moves (workspace_id, import_job_id) WHERE import_job_id IS NOT NULL;
CREATE INDEX asset_moves_ticket_idx
    ON public.asset_moves (workspace_id, ticket_id) WHERE ticket_id IS NOT NULL;
CREATE INDEX asset_moves_record_idx
    ON public.asset_moves (workspace_id, record_id) WHERE record_id IS NOT NULL;
CREATE INDEX asset_moves_loan_idx
    ON public.asset_moves (workspace_id, loan_id) WHERE loan_id IS NOT NULL;
CREATE INDEX asset_moves_rule_idx
    ON public.asset_moves (workspace_id, rule_id) WHERE rule_id IS NOT NULL;

ALTER TABLE public.asset_moves ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.asset_moves FORCE ROW LEVEL SECURITY;
CREATE POLICY asset_moves_workspace_isolation ON public.asset_moves
    USING (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer)
    WITH CHECK (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer);

-- Append-only: the app role adds and removes moves (an import's Remove, an
-- admin's correction) and edits only the note. Foreign-key actions still
-- clear the place, link and people columns, because they run as the owner.
GRANT SELECT, INSERT, DELETE ON TABLE public.asset_moves TO nosdesk_app;
GRANT UPDATE (note) ON TABLE public.asset_moves TO nosdesk_app;
GRANT USAGE, SELECT ON SEQUENCE public.asset_moves_id_seq TO nosdesk_app;

CREATE TRIGGER tr_audit_asset_moves AFTER INSERT OR DELETE OR UPDATE ON public.asset_moves
    FOR EACH ROW EXECUTE FUNCTION public.audit_log_trigger('id');

-- ---------------------------------------------------------------------------
-- Where the asset was when the work was done
-- ---------------------------------------------------------------------------

ALTER TABLE public.asset_records
    ADD COLUMN site_id integer,
    ADD COLUMN location_id integer;
ALTER TABLE public.asset_records
    ADD CONSTRAINT asset_records_site_id_fkey FOREIGN KEY (workspace_id, site_id)
        REFERENCES public.sites (workspace_id, id) ON DELETE SET NULL (site_id),
    ADD CONSTRAINT asset_records_location_id_fkey FOREIGN KEY (workspace_id, location_id)
        REFERENCES public.site_locations (workspace_id, id) ON DELETE SET NULL (location_id),
    ADD CONSTRAINT asset_records_location_site_fkey FOREIGN KEY (workspace_id, site_id, location_id)
        REFERENCES public.site_locations (workspace_id, site_id, id) ON DELETE SET NULL (location_id);
CREATE INDEX asset_records_site_idx
    ON public.asset_records (workspace_id, site_id) WHERE site_id IS NOT NULL;
CREATE INDEX asset_records_location_idx
    ON public.asset_records (workspace_id, location_id) WHERE location_id IS NOT NULL;

-- 'history': the move ledger gave the place for the day of the work.
ALTER TABLE public.asset_records
    DROP CONSTRAINT asset_records_snapshot_source_check,
    ADD CONSTRAINT asset_records_snapshot_source_check
        CHECK (snapshot_source IN ('entered', 'loan', 'current', 'history', 'none'));

-- Moving the work to another day takes the place of that day.
GRANT UPDATE (site_id, location_id) ON TABLE public.asset_records TO nosdesk_app;

-- `asset_moves.recorded_by` names only people of the row's workspace.
SELECT public.address_install_contact_guards();
