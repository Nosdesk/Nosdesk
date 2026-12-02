-- Clients (location 1.2, P14): the organisations a workspace serves,
-- NetBox's tenants. A client is a label on sites, people, assets and
-- tickets, never a level of the place tree.
--
-- The workspace stays the hard wall (row security, unchanged). Inside it,
-- `repository::places::access` decides which places a requester sees from
-- their client: their client's sites, and the sites with no client only
-- while the workspace has no clients at all.
--
-- A person belongs to at most one client in a workspace
-- (`user_profiles.client_id`). A domain names one client
-- (`client_domains`); it brings people into the client only once the
-- workspace trusts their address (`vouched` or better), which the
-- application checks. A ticket's client is set once when it opens and is
-- staff's to change after; an asset's client is whose equipment it is, set
-- explicitly, never inferred from where it stands.

-- ---------------------------------------------------------------------------
-- Clients
-- ---------------------------------------------------------------------------

CREATE TABLE public.clients (
    id            serial       PRIMARY KEY,
    workspace_id  integer      NOT NULL
                  DEFAULT (NULLIF(current_setting('app.workspace_id', true), ''))::integer
                  REFERENCES public.workspaces(id) ON DELETE CASCADE,
    name          varchar(200) NOT NULL
                  CONSTRAINT clients_name_check CHECK (btrim(name) <> ''),
    -- A short code ("ACME").
    code          varchar(32)
                  CONSTRAINT clients_code_check CHECK (btrim(code) <> ''),
    -- Staff only.
    notes         text,
    -- The id the client has in the system it came from (a Zendesk
    -- organization, a PSA's company), for imports that run again.
    external_ref  varchar(255),
    source        varchar(16)  NOT NULL DEFAULT 'manual'
                  CONSTRAINT clients_source_check CHECK (source IN ('manual', 'api', 'import')),
    -- The import that wrote the client, for Remove. No foreign key: import
    -- jobs never move between workspaces.
    import_job_id uuid,
    archived_at   timestamptz,
    created_at    timestamptz  NOT NULL DEFAULT now(),
    created_by    uuid         REFERENCES public.users(uuid) ON DELETE SET NULL,
    updated_at    timestamptz  NOT NULL DEFAULT now()
);
ALTER TABLE public.clients OWNER TO nosdesk_admin;
ALTER SEQUENCE public.clients_id_seq OWNER TO nosdesk_admin;

CREATE UNIQUE INDEX clients_workspace_id_id_key ON public.clients (workspace_id, id);
-- One live client per name.
CREATE UNIQUE INDEX clients_name_key
    ON public.clients (workspace_id, lower(name)) WHERE archived_at IS NULL;
CREATE UNIQUE INDEX clients_code_key
    ON public.clients (workspace_id, lower(code)) WHERE code IS NOT NULL;
CREATE UNIQUE INDEX clients_external_ref_key
    ON public.clients (workspace_id, external_ref) WHERE external_ref IS NOT NULL;
CREATE INDEX clients_import_job_idx
    ON public.clients (workspace_id, import_job_id) WHERE import_job_id IS NOT NULL;

ALTER TABLE public.clients ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.clients FORCE ROW LEVEL SECURITY;
CREATE POLICY clients_workspace_isolation ON public.clients
    USING (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer)
    WITH CHECK (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer);

GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE public.clients TO nosdesk_app;
GRANT USAGE, SELECT ON SEQUENCE public.clients_id_seq TO nosdesk_app;

CREATE TRIGGER set_updated_at BEFORE UPDATE ON public.clients
    FOR EACH ROW EXECUTE FUNCTION public.diesel_set_updated_at();
CREATE TRIGGER tr_audit_clients AFTER INSERT OR DELETE OR UPDATE ON public.clients
    FOR EACH ROW EXECUTE FUNCTION public.audit_log_trigger('id');

-- ---------------------------------------------------------------------------
-- A client's mail domains
-- ---------------------------------------------------------------------------

CREATE TABLE public.client_domains (
    id           serial       PRIMARY KEY,
    workspace_id integer      NOT NULL
                 DEFAULT (NULLIF(current_setting('app.workspace_id', true), ''))::integer
                 REFERENCES public.workspaces(id) ON DELETE CASCADE,
    client_id    integer      NOT NULL,
    -- Lowercased, no leading "@". Free-mail domains and the workspace's own
    -- are refused by the application.
    domain       varchar(253) NOT NULL
                 CONSTRAINT client_domains_domain_check
                 CHECK (btrim(domain) <> '' AND domain = lower(domain) AND domain NOT LIKE '@%'),
    created_at   timestamptz  NOT NULL DEFAULT now(),
    created_by   uuid         REFERENCES public.users(uuid) ON DELETE SET NULL,
    CONSTRAINT client_domains_client_id_fkey FOREIGN KEY (workspace_id, client_id)
        REFERENCES public.clients (workspace_id, id) ON DELETE CASCADE
);
ALTER TABLE public.client_domains OWNER TO nosdesk_admin;
ALTER SEQUENCE public.client_domains_id_seq OWNER TO nosdesk_admin;

CREATE UNIQUE INDEX client_domains_workspace_id_id_key ON public.client_domains (workspace_id, id);
-- A domain names one client.
CREATE UNIQUE INDEX client_domains_domain_key ON public.client_domains (workspace_id, domain);
CREATE INDEX client_domains_client_idx ON public.client_domains (workspace_id, client_id);

ALTER TABLE public.client_domains ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.client_domains FORCE ROW LEVEL SECURITY;
CREATE POLICY client_domains_workspace_isolation ON public.client_domains
    USING (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer)
    WITH CHECK (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer);

GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE public.client_domains TO nosdesk_app;
GRANT USAGE, SELECT ON SEQUENCE public.client_domains_id_seq TO nosdesk_app;

CREATE TRIGGER tr_audit_client_domains AFTER INSERT OR DELETE OR UPDATE ON public.client_domains
    FOR EACH ROW EXECUTE FUNCTION public.audit_log_trigger('id');

-- ---------------------------------------------------------------------------
-- The client of a person, a site, an asset and a ticket
-- ---------------------------------------------------------------------------

-- Nullable columns rewrite no rows, so no audit trigger fires. Each takes
-- the two-column key, which the workspace archive follows; archiving a
-- client keeps every label, and only the workspace's own deletion removes
-- one.

-- A person of the workspace belongs to at most one client there.
-- `client_source` says how: set by staff, joined by a trusted address's
-- domain, imported, or from the directory.
ALTER TABLE public.user_profiles
    ADD COLUMN client_id integer,
    ADD COLUMN client_source varchar(16)
        CONSTRAINT user_profiles_client_source_check
        CHECK (client_source IN ('manual', 'domain', 'import', 'directory'));
ALTER TABLE public.user_profiles
    ADD CONSTRAINT user_profiles_client_id_fkey FOREIGN KEY (workspace_id, client_id)
    REFERENCES public.clients (workspace_id, id) ON DELETE SET NULL (client_id);
CREATE INDEX user_profiles_client_idx
    ON public.user_profiles (workspace_id, client_id) WHERE client_id IS NOT NULL;

-- A site with no client is the workspace's own.
ALTER TABLE public.sites ADD COLUMN client_id integer;
ALTER TABLE public.sites
    ADD CONSTRAINT sites_client_id_fkey FOREIGN KEY (workspace_id, client_id)
    REFERENCES public.clients (workspace_id, id) ON DELETE SET NULL (client_id);
CREATE INDEX sites_client_idx ON public.sites (workspace_id, client_id);
-- One live site per name per client, so two clients can each have a "Head
-- office". The name of the constraint stays, as the application reads it.
DROP INDEX public.sites_name_key;
CREATE UNIQUE INDEX sites_name_key
    ON public.sites (workspace_id, coalesce(client_id, 0), lower(name)) WHERE archived_at IS NULL;

-- Whose equipment it is: independent of where it stands.
ALTER TABLE public.assets ADD COLUMN client_id integer;
ALTER TABLE public.assets
    ADD CONSTRAINT assets_client_id_fkey FOREIGN KEY (workspace_id, client_id)
    REFERENCES public.clients (workspace_id, id) ON DELETE SET NULL (client_id);
CREATE INDEX assets_client_idx
    ON public.assets (workspace_id, client_id) WHERE client_id IS NOT NULL;

-- Who the job is for: set once when the ticket opens, staff's after that.
ALTER TABLE public.tickets ADD COLUMN client_id integer;
ALTER TABLE public.tickets
    ADD CONSTRAINT tickets_client_id_fkey FOREIGN KEY (workspace_id, client_id)
    REFERENCES public.clients (workspace_id, id) ON DELETE SET NULL (client_id);
CREATE INDEX tickets_client_idx
    ON public.tickets (workspace_id, client_id) WHERE client_id IS NOT NULL;

-- The new user columns name only people of the row's workspace.
SELECT public.address_install_contact_guards();
