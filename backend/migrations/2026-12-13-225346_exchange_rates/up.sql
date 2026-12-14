-- Exchange rates, for the approximate total a reader sees in their own
-- currency beside the per-currency totals. A converted figure is display
-- only: nothing here is ever written back to a stored amount.
--
-- `exchange_rates` holds published reference rates, deployment-wide: they
-- are public figures, not workspace data, so the table has no workspace and
-- no row-level security. Only the scheduled fetch writes it, as the owner;
-- the application role reads it. Each rate is 1 `base` = `rate` `quote` on
-- `rate_date`, the day the publisher dated it. `fetched_at` is when Nosdesk
-- last read it, which spaces the fetches out.
CREATE TABLE public.exchange_rates (
    rate_date  date          NOT NULL,
    base       char(3)       NOT NULL
               CONSTRAINT exchange_rates_base_check CHECK (base ~ '^[A-Z]{3}$'),
    quote      char(3)       NOT NULL
               CONSTRAINT exchange_rates_quote_check CHECK (quote ~ '^[A-Z]{3}$'),
    rate       numeric(24, 10) NOT NULL
               CONSTRAINT exchange_rates_rate_check CHECK (rate > 0),
    source     text          NOT NULL
               CONSTRAINT exchange_rates_source_check CHECK (source IN ('ecb')),
    fetched_at timestamptz   NOT NULL DEFAULT now(),
    PRIMARY KEY (source, rate_date, base, quote)
);
ALTER TABLE public.exchange_rates OWNER TO nosdesk_admin;
GRANT SELECT ON TABLE public.exchange_rates TO nosdesk_app;

-- Rates a workspace's admins entered by hand: 1 `base` = `rate` `quote`.
-- They win over fetched rates for the same pair, in either direction.
CREATE TABLE public.workspace_exchange_rates (
    workspace_id integer     NOT NULL
                 DEFAULT (NULLIF(current_setting('app.workspace_id', true), ''))::integer
                 REFERENCES public.workspaces(id) ON DELETE CASCADE,
    base         char(3)     NOT NULL
                 CONSTRAINT workspace_exchange_rates_base_check CHECK (base ~ '^[A-Z]{3}$'),
    quote        char(3)     NOT NULL
                 CONSTRAINT workspace_exchange_rates_quote_check CHECK (quote ~ '^[A-Z]{3}$'),
    rate         numeric(24, 10) NOT NULL
                 CONSTRAINT workspace_exchange_rates_rate_check CHECK (rate > 0),
    -- The pair as one key, `USD/AUD`, which the audit rows name.
    pair         text        GENERATED ALWAYS AS (base::text || '/' || quote::text) STORED NOT NULL,
    updated_at   timestamptz NOT NULL DEFAULT now(),
    updated_by   uuid        REFERENCES public.users(uuid) ON DELETE SET NULL,
    PRIMARY KEY (workspace_id, base, quote),
    CONSTRAINT workspace_exchange_rates_pair_check CHECK (base <> quote)
);
ALTER TABLE public.workspace_exchange_rates OWNER TO nosdesk_admin;

ALTER TABLE public.workspace_exchange_rates ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.workspace_exchange_rates FORCE ROW LEVEL SECURITY;
CREATE POLICY workspace_exchange_rates_workspace_isolation ON public.workspace_exchange_rates
    USING (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer)
    WITH CHECK (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer);

GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE public.workspace_exchange_rates TO nosdesk_app;

CREATE TRIGGER tr_audit_workspace_exchange_rates AFTER INSERT OR DELETE OR UPDATE
    ON public.workspace_exchange_rates
    FOR EACH ROW EXECUTE FUNCTION public.audit_log_trigger('pair');

-- Which rates a workspace converts with: `off`, `ecb` (the European Central
-- Bank's daily reference rates, with any entered by hand winning) or
-- `manual` (only those entered by hand). Null follows the deployment:
-- Nosdesk Cloud fetches the reference rates, a self-hosted server makes no
-- outbound call until an admin turns them on.
ALTER TABLE public.site_settings
    ADD COLUMN exchange_rates text
        CONSTRAINT site_settings_exchange_rates_check
        CHECK (exchange_rates IN ('off', 'ecb', 'manual'));

INSERT INTO public.data_class_table_entries (table_name, class) VALUES
    ('exchange_rates', 'content'),
    ('workspace_exchange_rates', 'content');
INSERT INTO public.data_class_column_entries (table_name, column_name, class) VALUES
    ('exchange_rates', 'base', 'content'),
    ('exchange_rates', 'quote', 'content'),
    ('exchange_rates', 'source', 'content'),
    ('workspace_exchange_rates', 'base', 'content'),
    ('workspace_exchange_rates', 'quote', 'content'),
    ('workspace_exchange_rates', 'pair', 'content'),
    ('site_settings', 'exchange_rates', 'content');

-- Every user column of a workspace table keeps a contact in its home.
SELECT public.address_install_contact_guards();
