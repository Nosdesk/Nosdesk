DELETE FROM public.data_class_column_entries
    WHERE table_name = 'site_settings' AND column_name = 'country_code';
ALTER TABLE public.site_settings
    DROP COLUMN IF EXISTS regional_confirmed_by,
    DROP COLUMN IF EXISTS regional_confirmed_at,
    DROP COLUMN IF EXISTS country_code;
SELECT public.address_install_contact_guards();
