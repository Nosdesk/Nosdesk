-- Regional settings: the workspace's country, and whether an admin has
-- confirmed its regional values (language, time zone, country, currency).
-- `default_locale` and `default_timezone` always hold a value, so "never set"
-- is its own fact: `regional_confirmed_at IS NULL`. Saving the regional
-- settings stamps it. Every existing workspace reads as never set.
--
-- A workspace without a currency used to take USD from its en-US locale for
-- an amount written without one. The resolver no longer guesses, so a
-- workspace whose stored money (purchase costs, record costs, and money
-- values in asset, record, model and person fields) is all in one currency
-- gets that currency as its own: it is the one it has been using. Mixed or
-- no stored money stays unset, and nothing is confirmed. The audit trigger
-- is off around the backfill: it needs app.workspace_id, which a migration
-- session doesn't set (NDX01).
ALTER TABLE public.site_settings
    ADD COLUMN country_code char(2)
        CONSTRAINT site_settings_country_code_check
        CHECK (country_code ~ '^[A-Z]{2}$'),
    ADD COLUMN regional_confirmed_at timestamptz,
    ADD COLUMN regional_confirmed_by uuid
        CONSTRAINT site_settings_regional_confirmed_by_fkey
        REFERENCES public.users(uuid) ON DELETE SET NULL;

INSERT INTO public.data_class_column_entries (table_name, column_name, class) VALUES
    ('site_settings', 'country_code', 'content');
-- Every user column of a workspace table keeps a contact in its home.
SELECT public.address_install_contact_guards();

ALTER TABLE public.site_settings DISABLE TRIGGER tr_audit_site_settings;

DO $backfill$
DECLARE
    given integer;
    mixed integer;
    none integer;
BEGIN
    CREATE TEMPORARY TABLE stored_currencies ON COMMIT DROP AS
    WITH money AS (
        SELECT workspace_id, purchase_cost_currency::text AS code
        FROM public.assets WHERE purchase_cost_currency IS NOT NULL
        UNION ALL
        SELECT workspace_id, cost_currency::text
        FROM public.asset_records WHERE cost_currency IS NOT NULL
        UNION ALL
        SELECT j.workspace_id, upper(btrim(v ->> 'currency'))
        FROM (
            SELECT workspace_id, attributes AS doc FROM public.assets
            UNION ALL SELECT workspace_id, attributes FROM public.asset_records
            UNION ALL SELECT workspace_id, default_attributes FROM public.asset_models
            UNION ALL SELECT workspace_id, custom_fields FROM public.user_profiles
        ) j
        CROSS JOIN LATERAL jsonb_each(
            CASE WHEN jsonb_typeof(j.doc) = 'object' THEN j.doc ELSE '{}'::jsonb END
        ) AS e(k, v)
        WHERE jsonb_typeof(v) = 'object'
          AND v ? 'amount'
          AND jsonb_typeof(v -> 'currency') = 'string'
    )
    SELECT workspace_id, array_agg(DISTINCT btrim(code)) AS codes
    FROM money
    WHERE btrim(code) ~ '^[A-Z]{3}$'
    GROUP BY workspace_id;

    -- A workspace may have no settings row yet (it is made on first read):
    -- one is made here with the currency, every other column its default.
    INSERT INTO public.site_settings (workspace_id, currency_code)
    SELECT c.workspace_id, c.codes[1]
    FROM stored_currencies c
    WHERE cardinality(c.codes) = 1
    ON CONFLICT (workspace_id) DO UPDATE
        SET currency_code = EXCLUDED.currency_code
        WHERE site_settings.currency_code IS NULL;
    GET DIAGNOSTICS given = ROW_COUNT;

    SELECT count(*) INTO mixed
    FROM stored_currencies c
    LEFT JOIN public.site_settings s USING (workspace_id)
    WHERE cardinality(c.codes) > 1 AND s.currency_code IS NULL;

    SELECT count(*) INTO none
    FROM public.workspaces w
    LEFT JOIN public.site_settings s ON s.workspace_id = w.id
    WHERE s.currency_code IS NULL
      AND NOT EXISTS (SELECT 1 FROM stored_currencies c WHERE c.workspace_id = w.id);

    RAISE NOTICE 'regional settings: % workspaces given the one currency their stored money uses; '
                 '% left without a currency (mixed currencies), % left without one (no stored money)',
        given, mixed, none;
END
$backfill$;

ALTER TABLE public.site_settings ENABLE TRIGGER tr_audit_site_settings;
