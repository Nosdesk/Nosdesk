-- Regional settings: the workspace's country, and whether an admin has
-- confirmed its regional values (language, time zone, country, currency).
-- `default_locale` and `default_timezone` always hold a value, so "never set"
-- is its own fact: `regional_confirmed_at IS NULL`. Saving the regional
-- settings stamps it. No backfill: every existing workspace reads as never
-- set, and adding nullable columns rewrites no rows, so the site_settings
-- audit trigger doesn't fire.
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
