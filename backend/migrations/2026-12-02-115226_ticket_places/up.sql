-- A ticket's place (location 1.2, P7): where the job is.
--
-- One row per ticket at most. It links to a site, and a location inside it,
-- when the place is one (the ticket shows in "jobs at this site"), and keeps
-- a copy of the address, the pin and the name path as they were when the
-- place was chosen, so history never moves under a ticket:
--   - a site's pin correction follows to its open tickets whose copied
--     address still hashes as the site's;
--   - a site's address change asks: nothing is written, the read compares
--     hashes and offers Update or Keep;
--   - a closed ticket's place never changes, except by erasure.
--
-- Unnamed addresses (a person's home, a typed or searched address, a dropped
-- pin) are personal location: they reach staff over REST only. The sync
-- record names ids and flags, the audit log records that an address,
-- coordinate, label or hash column changed but never its value, and purge
-- coarsens a residential copy tied to the purged person to its suburb and
-- postcode (`repository::places::erasure`).
--
-- Every write refuses an empty place (no site, no address text, no pin).
-- The table doesn't: a site that goes takes its link with it (SET NULL), and
-- a site with no fixed address leaves nothing else behind, so a CHECK here
-- would refuse the site's or the workspace's deletion.
--
-- Replaces #1052's ticket_locations, which never merged.

CREATE TABLE public.ticket_places (
    ticket_id               integer      PRIMARY KEY,
    workspace_id            integer      NOT NULL
                            DEFAULT (NULLIF(current_setting('app.workspace_id', true), ''))::integer
                            REFERENCES public.workspaces(id) ON DELETE CASCADE,
    -- The link: NULL for an unnamed address.
    site_id                 integer,
    location_id             integer,
    -- The name path as chosen ("Head office › Level 2 › Studio B"), so a
    -- site that has gone still reads. NULL for an unnamed address.
    label                   varchar(255),
    -- The copy.
    street                  varchar(255),
    city                    varchar(128),
    region                  varchar(128),
    postal_code             varchar(32),
    country                 varchar(128),
    latitude                double precision,
    longitude               double precision,
    -- house, street or locality: how close the geocoder got. NULL for a pin
    -- set by hand.
    geocode_precision       varchar(16)
                            CONSTRAINT ticket_places_geocode_precision_check
                            CHECK (geocode_precision IN ('house', 'street', 'locality')),
    -- The dataset a pin came from, or 'manual' for a pin set by hand.
    geocode_source          varchar(64),
    -- False when the match sits in another suburb or postcode than asked.
    geocode_place_confirmed boolean,
    -- When the pin, or the finding that there is none, was settled.
    geocoded_at             timestamptz,
    -- The address hash the pin was settled for.
    geocoded_hash           varchar(80),
    -- The versioned hash of the copied address text (`v1:<sha256>`), from
    -- the same normaliser sites and people's addresses use.
    address_hash            varchar(80),
    -- What the place was chosen from.
    origin                  varchar(16)  NOT NULL
                            CONSTRAINT ticket_places_origin_check
                            CHECK (origin IN ('site', 'person_address', 'typed', 'pin')),
    -- The copied person's address type. Erasure reads it.
    origin_type             varchar(16)
                            CONSTRAINT ticket_places_origin_type_check
                            CHECK (origin_type IN ('work', 'home', 'other')),
    -- Whose address was copied, or whose home the residential site was.
    origin_person_uuid      uuid         REFERENCES public.users(uuid) ON DELETE SET NULL,
    -- Someone's home. True for a home address, a typed address or a pin
    -- with no site, and a residential site; staff can clear it.
    residential             boolean      NOT NULL,
    created_by              uuid         REFERENCES public.users(uuid) ON DELETE SET NULL,
    created_at              timestamptz  NOT NULL DEFAULT now(),
    updated_at              timestamptz  NOT NULL DEFAULT now(),
    CONSTRAINT ticket_places_ticket_id_fkey FOREIGN KEY (workspace_id, ticket_id)
        REFERENCES public.tickets (workspace_id, id) ON DELETE CASCADE,
    CONSTRAINT ticket_places_coordinates_check CHECK (
        (latitude IS NULL) = (longitude IS NULL)
        AND (latitude IS NULL OR latitude BETWEEN -90 AND 90)
        AND (longitude IS NULL OR longitude BETWEEN -180 AND 180)
    )
);
ALTER TABLE public.ticket_places OWNER TO nosdesk_admin;

-- Each id has its two-column key, which the archive follows; the
-- three-column key keeps the location inside the site.
ALTER TABLE public.ticket_places
    ADD CONSTRAINT ticket_places_site_id_fkey FOREIGN KEY (workspace_id, site_id)
    REFERENCES public.sites (workspace_id, id) ON DELETE SET NULL (site_id);
ALTER TABLE public.ticket_places
    ADD CONSTRAINT ticket_places_location_id_fkey FOREIGN KEY (workspace_id, location_id)
    REFERENCES public.site_locations (workspace_id, id) ON DELETE SET NULL (location_id);
ALTER TABLE public.ticket_places
    ADD CONSTRAINT ticket_places_location_site_fkey FOREIGN KEY (workspace_id, site_id, location_id)
    REFERENCES public.site_locations (workspace_id, site_id, id) ON DELETE SET NULL (location_id);

CREATE INDEX ticket_places_workspace_idx ON public.ticket_places (workspace_id);
-- Jobs at this site, and the pin correction that follows to them.
CREATE INDEX ticket_places_site_idx
    ON public.ticket_places (workspace_id, site_id) WHERE site_id IS NOT NULL;
CREATE INDEX ticket_places_location_idx
    ON public.ticket_places (workspace_id, location_id) WHERE location_id IS NOT NULL;
-- Jobs at this address, staff only.
CREATE INDEX ticket_places_address_hash_idx
    ON public.ticket_places (workspace_id, address_hash) WHERE address_hash IS NOT NULL;
-- Erasure finds a purged person's copies in every workspace.
CREATE INDEX ticket_places_origin_person_idx
    ON public.ticket_places (origin_person_uuid) WHERE origin_person_uuid IS NOT NULL;
CREATE INDEX ticket_places_created_by_idx
    ON public.ticket_places (created_by) WHERE created_by IS NOT NULL;

ALTER TABLE public.ticket_places ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.ticket_places FORCE ROW LEVEL SECURITY;
CREATE POLICY ticket_places_workspace_isolation ON public.ticket_places
    USING (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer)
    WITH CHECK (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer);

GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE public.ticket_places TO nosdesk_app;

CREATE TRIGGER set_updated_at BEFORE UPDATE ON public.ticket_places
    FOR EACH ROW EXECUTE FUNCTION public.diesel_set_updated_at();
-- Who changed a ticket's place and when, and which parts changed: never the
-- address, the coordinates, the name path or the hashes.
CREATE TRIGGER tr_audit_ticket_places AFTER INSERT OR DELETE OR UPDATE ON public.ticket_places
    FOR EACH ROW EXECUTE FUNCTION public.audit_log_trigger(
        'ticket_id', 'label', 'street', 'city', 'region', 'postal_code', 'country',
        'latitude', 'longitude', 'address_hash', 'geocoded_hash');

-- The new user columns name only people of the row's workspace.
SELECT public.address_install_contact_guards();

-- When a site's address text last changed (by its hash): the date an open
-- ticket's place card gives when it asks whether to follow the move. NULL
-- for a site whose address hasn't changed since this column arrived.
ALTER TABLE public.sites ADD COLUMN address_changed_at timestamptz;
