-- Places (location 1.2, P5): sites, the locations nested inside each site,
-- the people to contact at a site, and where a person works.
--
-- A site is a named place with an address and a pin, or with neither: a van
-- has no fixed address. A location is a named spot inside exactly one site
-- (a building, floor, room, rack or shelf), nested at most eight levels deep.
-- Regions are derived from addresses, never typed.
--
-- Nothing here geocodes. Sites store the address text and an optional pin
-- set by hand; the geocoder fills `address_hash` and the geocode columns when
-- it arrives. Locations take a hand-set pin or none.
--
-- The audit log records that an address, coordinate or address hash column
-- changed, never its value. Site and location notes are staff only on every
-- surface, which the application enforces.

-- ---------------------------------------------------------------------------
-- Sites
-- ---------------------------------------------------------------------------

CREATE TABLE public.sites (
    id                      serial       PRIMARY KEY,
    workspace_id            integer      NOT NULL
                            DEFAULT (NULLIF(current_setting('app.workspace_id', true), ''))::integer
                            REFERENCES public.workspaces(id) ON DELETE CASCADE,
    name                    varchar(200) NOT NULL
                            CONSTRAINT sites_name_check CHECK (btrim(name) <> ''),
    -- A short code voice and imports match on ("SYD-HQ").
    code                    varchar(32)
                            CONSTRAINT sites_code_check CHECK (btrim(code) <> ''),
    -- A catalogue key or free text (office, school, vehicle). Display only.
    kind                    varchar(32),
    status                  varchar(16)  NOT NULL DEFAULT 'active'
                            CONSTRAINT sites_status_check CHECK (status IN ('planned', 'active', 'closed')),
    -- All nullable: a site may have no fixed address.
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
                            CONSTRAINT sites_geocode_precision_check
                            CHECK (geocode_precision IN ('house', 'street', 'locality')),
    -- The dataset a pin came from, or 'manual' for a pin set by hand.
    geocode_source          varchar(64),
    -- False when the match sits in another suburb or postcode than asked.
    geocode_place_confirmed boolean,
    geocoded_at             timestamptz,
    -- The address hash the pin was geocoded from.
    geocoded_hash           varchar(80),
    -- The versioned hash of the normalised address text (`v1:<sha256>`).
    address_hash            varchar(80),
    -- IANA zone; NULL means the workspace's.
    time_zone               varchar(64),
    -- Getting in: parking, reception, keys. Staff only.
    notes                   text,
    -- Made from someone's home address. Erasure and every exit read it.
    residential             boolean      NOT NULL DEFAULT false,
    -- Whose address the site was made from.
    origin_person_uuid      uuid         REFERENCES public.users(uuid) ON DELETE SET NULL,
    -- The id the site has in the system it came from.
    external_ref            varchar(255),
    source                  varchar(16)  NOT NULL DEFAULT 'manual'
                            CONSTRAINT sites_source_check CHECK (source IN ('manual', 'api', 'import')),
    -- The CSV import that wrote the site, for Remove. No foreign key: import
    -- jobs never move between workspaces.
    import_job_id           uuid,
    created_at              timestamptz  NOT NULL DEFAULT now(),
    created_by              uuid         REFERENCES public.users(uuid) ON DELETE SET NULL,
    updated_at              timestamptz  NOT NULL DEFAULT now(),
    archived_at             timestamptz,
    CONSTRAINT sites_coordinates_check CHECK (
        (latitude IS NULL) = (longitude IS NULL)
        AND (latitude IS NULL OR latitude BETWEEN -90 AND 90)
        AND (longitude IS NULL OR longitude BETWEEN -180 AND 180)
    )
);
ALTER TABLE public.sites OWNER TO nosdesk_admin;
ALTER SEQUENCE public.sites_id_seq OWNER TO nosdesk_admin;

CREATE UNIQUE INDEX sites_workspace_id_id_key ON public.sites (workspace_id, id);
-- One live site per name. Clients (P14) widen this to one per name per client.
CREATE UNIQUE INDEX sites_name_key
    ON public.sites (workspace_id, lower(name)) WHERE archived_at IS NULL;
CREATE UNIQUE INDEX sites_code_key
    ON public.sites (workspace_id, lower(code)) WHERE code IS NOT NULL;
CREATE UNIQUE INDEX sites_external_ref_key
    ON public.sites (workspace_id, external_ref) WHERE external_ref IS NOT NULL;
CREATE INDEX sites_name_idx ON public.sites (workspace_id, lower(name));
CREATE INDEX sites_address_hash_idx
    ON public.sites (workspace_id, address_hash) WHERE address_hash IS NOT NULL;
-- Bounding boxes on the map.
CREATE INDEX sites_latitude_idx
    ON public.sites (workspace_id, latitude) WHERE latitude IS NOT NULL;
CREATE INDEX sites_origin_person_idx
    ON public.sites (origin_person_uuid) WHERE origin_person_uuid IS NOT NULL;
CREATE INDEX sites_import_job_idx
    ON public.sites (workspace_id, import_job_id) WHERE import_job_id IS NOT NULL;

ALTER TABLE public.sites ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.sites FORCE ROW LEVEL SECURITY;
CREATE POLICY sites_workspace_isolation ON public.sites
    USING (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer)
    WITH CHECK (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer);

GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE public.sites TO nosdesk_app;
GRANT USAGE, SELECT ON SEQUENCE public.sites_id_seq TO nosdesk_app;

CREATE TRIGGER set_updated_at BEFORE UPDATE ON public.sites
    FOR EACH ROW EXECUTE FUNCTION public.diesel_set_updated_at();
CREATE TRIGGER tr_audit_sites AFTER INSERT OR DELETE OR UPDATE ON public.sites
    FOR EACH ROW EXECUTE FUNCTION public.audit_log_trigger(
        'id', 'street', 'city', 'region', 'postal_code', 'country',
        'latitude', 'longitude', 'address_hash', 'geocoded_hash');

-- ---------------------------------------------------------------------------
-- Locations inside a site
-- ---------------------------------------------------------------------------

CREATE TABLE public.site_locations (
    id           serial       PRIMARY KEY,
    workspace_id integer      NOT NULL
                 DEFAULT (NULLIF(current_setting('app.workspace_id', true), ''))::integer
                 REFERENCES public.workspaces(id) ON DELETE CASCADE,
    site_id      integer      NOT NULL,
    -- NULL is the top level of the site.
    parent_id    integer,
    name         varchar(120) NOT NULL
                 CONSTRAINT site_locations_name_check CHECK (btrim(name) <> ''),
    -- building, floor, room, area, rack, shelf, vehicle bay. Display only.
    kind         varchar(32),
    -- 1 at the top level of the site. Set by site_locations_tree_guard.
    depth        smallint     NOT NULL DEFAULT 1
                 CONSTRAINT site_locations_depth_check CHECK (depth BETWEEN 1 AND 8),
    sort_order   integer      NOT NULL DEFAULT 0,
    -- A pin set by hand (a building on a campus); otherwise the site's.
    latitude     double precision,
    longitude    double precision,
    -- Staff only.
    notes        text,
    archived_at  timestamptz,
    created_at   timestamptz  NOT NULL DEFAULT now(),
    created_by   uuid         REFERENCES public.users(uuid) ON DELETE SET NULL,
    updated_at   timestamptz  NOT NULL DEFAULT now(),
    CONSTRAINT site_locations_site_id_fkey FOREIGN KEY (workspace_id, site_id)
        REFERENCES public.sites (workspace_id, id) ON DELETE CASCADE,
    CONSTRAINT site_locations_coordinates_check CHECK (
        (latitude IS NULL) = (longitude IS NULL)
        AND (latitude IS NULL OR latitude BETWEEN -90 AND 90)
        AND (longitude IS NULL OR longitude BETWEEN -180 AND 180)
    ),
    CONSTRAINT site_locations_parent_check CHECK (parent_id <> id)
);
ALTER TABLE public.site_locations OWNER TO nosdesk_admin;
ALTER SEQUENCE public.site_locations_id_seq OWNER TO nosdesk_admin;

CREATE UNIQUE INDEX site_locations_workspace_id_id_key ON public.site_locations (workspace_id, id);
-- The target of the three-column keys that hold a location inside its site.
CREATE UNIQUE INDEX site_locations_workspace_site_id_key
    ON public.site_locations (workspace_id, site_id, id);
-- One live location per name under the same parent.
CREATE UNIQUE INDEX site_locations_name_key
    ON public.site_locations (workspace_id, site_id, coalesce(parent_id, 0), lower(name))
    WHERE archived_at IS NULL;
CREATE INDEX site_locations_parent_idx
    ON public.site_locations (workspace_id, parent_id) WHERE parent_id IS NOT NULL;

-- A parent is in the same site: the two-column key the archive follows, and
-- the three-column key that keeps the pair together.
ALTER TABLE public.site_locations
    ADD CONSTRAINT site_locations_parent_id_fkey FOREIGN KEY (workspace_id, parent_id)
    REFERENCES public.site_locations (workspace_id, id) ON DELETE CASCADE;
ALTER TABLE public.site_locations
    ADD CONSTRAINT site_locations_parent_site_fkey FOREIGN KEY (workspace_id, site_id, parent_id)
    REFERENCES public.site_locations (workspace_id, site_id, id) ON DELETE CASCADE;

ALTER TABLE public.site_locations ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.site_locations FORCE ROW LEVEL SECURITY;
CREATE POLICY site_locations_workspace_isolation ON public.site_locations
    USING (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer)
    WITH CHECK (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer);

GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE public.site_locations TO nosdesk_app;
GRANT USAGE, SELECT ON SEQUENCE public.site_locations_id_seq TO nosdesk_app;

-- The tree's rules: a location never changes site (make it again in the
-- other site), its parent is in its own site and never itself or one of its
-- descendants, and nothing sits deeper than eight levels. Depth is set here,
-- from the parent.
CREATE FUNCTION public.site_locations_tree_guard() RETURNS trigger
    LANGUAGE plpgsql
    SET search_path = pg_catalog, public
    AS $$
DECLARE
    v_parent_site  integer;
    v_parent_depth smallint;
    v_below        integer := 0;
BEGIN
    IF TG_OP = 'UPDATE' AND NEW.site_id IS DISTINCT FROM OLD.site_id THEN
        RAISE EXCEPTION 'a location stays in its site'
            USING ERRCODE = 'check_violation', CONSTRAINT = 'site_locations_same_site';
    END IF;

    IF NEW.parent_id IS NULL THEN
        NEW.depth := 1;
    ELSE
        SELECT l.site_id, l.depth INTO v_parent_site, v_parent_depth
        FROM public.site_locations l
        WHERE l.workspace_id = NEW.workspace_id AND l.id = NEW.parent_id;
        -- A parent that doesn't exist is the foreign key's to report.
        IF NOT FOUND THEN
            RETURN NEW;
        END IF;
        IF v_parent_site <> NEW.site_id THEN
            RAISE EXCEPTION 'a location''s parent is in its own site'
                USING ERRCODE = 'check_violation', CONSTRAINT = 'site_locations_parent_site';
        END IF;
        IF TG_OP = 'UPDATE' AND EXISTS (
            WITH RECURSIVE below(id, n) AS (
                SELECT NEW.id, 0
                UNION ALL
                SELECT c.id, below.n + 1
                FROM public.site_locations c
                JOIN below ON c.parent_id = below.id
                WHERE c.workspace_id = NEW.workspace_id AND below.n < 8
            )
            SELECT 1 FROM below WHERE below.id = NEW.parent_id
        ) THEN
            RAISE EXCEPTION 'a location can''t sit inside itself'
                USING ERRCODE = 'check_violation', CONSTRAINT = 'site_locations_cycle';
        END IF;
        NEW.depth := v_parent_depth + 1;
    END IF;

    -- A moved location takes its descendants with it: the deepest of them
    -- must still fit.
    IF TG_OP = 'UPDATE' THEN
        WITH RECURSIVE below(id, n) AS (
            SELECT c.id, 1
            FROM public.site_locations c
            WHERE c.workspace_id = NEW.workspace_id AND c.parent_id = NEW.id
            UNION ALL
            SELECT c.id, below.n + 1
            FROM public.site_locations c
            JOIN below ON c.parent_id = below.id
            WHERE c.workspace_id = NEW.workspace_id AND below.n < 8
        )
        SELECT coalesce(max(n), 0) INTO v_below FROM below;
    END IF;
    IF NEW.depth + v_below > 8 THEN
        RAISE EXCEPTION 'locations nest at most eight levels deep'
            USING ERRCODE = 'check_violation', CONSTRAINT = 'site_locations_depth';
    END IF;
    RETURN NEW;
END
$$;
ALTER FUNCTION public.site_locations_tree_guard() OWNER TO nosdesk_admin;
CREATE TRIGGER site_locations_tree_guard
    BEFORE INSERT OR UPDATE OF site_id, parent_id ON public.site_locations
    FOR EACH ROW EXECUTE FUNCTION public.site_locations_tree_guard();

-- A move shifts every descendant's depth by the moved location's change.
-- Writing only `depth` fires neither this trigger nor the guard again.
CREATE FUNCTION public.site_locations_depth_follow() RETURNS trigger
    LANGUAGE plpgsql
    SET search_path = pg_catalog, public
    AS $$
BEGIN
    IF NEW.depth IS DISTINCT FROM OLD.depth THEN
        WITH RECURSIVE below(id, n) AS (
            SELECT c.id, 1
            FROM public.site_locations c
            WHERE c.workspace_id = NEW.workspace_id AND c.parent_id = NEW.id
            UNION ALL
            SELECT c.id, below.n + 1
            FROM public.site_locations c
            JOIN below ON c.parent_id = below.id
            WHERE c.workspace_id = NEW.workspace_id AND below.n < 8
        )
        UPDATE public.site_locations l
           SET depth = NEW.depth + below.n
          FROM below
         WHERE l.workspace_id = NEW.workspace_id AND l.id = below.id;
    END IF;
    RETURN NULL;
END
$$;
ALTER FUNCTION public.site_locations_depth_follow() OWNER TO nosdesk_admin;
CREATE TRIGGER site_locations_depth_follow
    AFTER UPDATE OF parent_id ON public.site_locations
    FOR EACH ROW EXECUTE FUNCTION public.site_locations_depth_follow();

CREATE TRIGGER set_updated_at BEFORE UPDATE ON public.site_locations
    FOR EACH ROW EXECUTE FUNCTION public.diesel_set_updated_at();
CREATE TRIGGER tr_audit_site_locations AFTER INSERT OR DELETE OR UPDATE ON public.site_locations
    FOR EACH ROW EXECUTE FUNCTION public.audit_log_trigger('id', 'latitude', 'longitude');

-- ---------------------------------------------------------------------------
-- The people to contact at a site
-- ---------------------------------------------------------------------------

CREATE TABLE public.site_contacts (
    id           serial      PRIMARY KEY,
    workspace_id integer     NOT NULL
                 DEFAULT (NULLIF(current_setting('app.workspace_id', true), ''))::integer
                 REFERENCES public.workspaces(id) ON DELETE CASCADE,
    site_id      integer     NOT NULL,
    user_uuid    uuid        NOT NULL REFERENCES public.users(uuid) ON DELETE CASCADE,
    -- A catalogue key (primary, after_hours, keys, billing) or free text.
    role         varchar(32),
    -- 1 first.
    priority     smallint    NOT NULL DEFAULT 1
                 CONSTRAINT site_contacts_priority_check CHECK (priority BETWEEN 1 AND 100),
    created_at   timestamptz NOT NULL DEFAULT now(),
    created_by   uuid        REFERENCES public.users(uuid) ON DELETE SET NULL,
    CONSTRAINT site_contacts_site_id_fkey FOREIGN KEY (workspace_id, site_id)
        REFERENCES public.sites (workspace_id, id) ON DELETE CASCADE
);
ALTER TABLE public.site_contacts OWNER TO nosdesk_admin;
ALTER SEQUENCE public.site_contacts_id_seq OWNER TO nosdesk_admin;

CREATE UNIQUE INDEX site_contacts_workspace_id_id_key ON public.site_contacts (workspace_id, id);
CREATE UNIQUE INDEX site_contacts_site_user_key
    ON public.site_contacts (workspace_id, site_id, user_uuid);
CREATE INDEX site_contacts_user_idx ON public.site_contacts (user_uuid);

ALTER TABLE public.site_contacts ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.site_contacts FORCE ROW LEVEL SECURITY;
CREATE POLICY site_contacts_workspace_isolation ON public.site_contacts
    USING (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer)
    WITH CHECK (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer);

GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE public.site_contacts TO nosdesk_app;
GRANT USAGE, SELECT ON SEQUENCE public.site_contacts_id_seq TO nosdesk_app;

CREATE TRIGGER tr_audit_site_contacts AFTER INSERT OR DELETE OR UPDATE ON public.site_contacts
    FOR EACH ROW EXECUTE FUNCTION public.audit_log_trigger('id');

-- ---------------------------------------------------------------------------
-- Where a person works
-- ---------------------------------------------------------------------------

-- Nullable columns rewrite no rows, so the user_profiles audit trigger doesn't
-- fire. Each id has its two-column key; the three-column key keeps the
-- location inside the site.
ALTER TABLE public.user_profiles
    ADD COLUMN site_id integer,
    ADD COLUMN location_id integer;
ALTER TABLE public.user_profiles
    ADD CONSTRAINT user_profiles_site_id_fkey FOREIGN KEY (workspace_id, site_id)
    REFERENCES public.sites (workspace_id, id) ON DELETE SET NULL (site_id);
ALTER TABLE public.user_profiles
    ADD CONSTRAINT user_profiles_location_id_fkey FOREIGN KEY (workspace_id, location_id)
    REFERENCES public.site_locations (workspace_id, id) ON DELETE SET NULL (location_id);
ALTER TABLE public.user_profiles
    ADD CONSTRAINT user_profiles_location_site_fkey FOREIGN KEY (workspace_id, site_id, location_id)
    REFERENCES public.site_locations (workspace_id, site_id, id) ON DELETE SET NULL (location_id);
CREATE INDEX user_profiles_site_idx
    ON public.user_profiles (workspace_id, site_id) WHERE site_id IS NOT NULL;
CREATE INDEX user_profiles_location_idx
    ON public.user_profiles (workspace_id, location_id) WHERE location_id IS NOT NULL;

-- The new user columns name only people of the row's workspace.
SELECT public.address_install_contact_guards();
