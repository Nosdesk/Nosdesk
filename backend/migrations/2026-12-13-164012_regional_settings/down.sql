-- The currency the up migration gave a workspace from its stored money stays:
-- it is the one those amounts are in.
DELETE FROM public.data_class_column_entries
    WHERE table_name = 'site_settings' AND column_name = 'country_code';
-- The contact guard names regional_confirmed_by in its UPDATE OF list, which
-- keeps the column; drop it first and install the guards again after.
DROP TRIGGER IF EXISTS contact_reference_guard ON public.site_settings;
ALTER TABLE public.site_settings
    DROP COLUMN IF EXISTS regional_confirmed_by,
    DROP COLUMN IF EXISTS regional_confirmed_at,
    DROP COLUMN IF EXISTS country_code;
SELECT public.address_install_contact_guards();
