REVOKE UPDATE (site_id, location_id) ON TABLE public.asset_records FROM nosdesk_app;
UPDATE public.asset_records SET snapshot_source = 'none' WHERE snapshot_source = 'history';
ALTER TABLE public.asset_records
    DROP CONSTRAINT asset_records_snapshot_source_check,
    ADD CONSTRAINT asset_records_snapshot_source_check
        CHECK (snapshot_source IN ('entered', 'loan', 'current', 'none'));
DROP INDEX IF EXISTS public.asset_records_location_idx;
DROP INDEX IF EXISTS public.asset_records_site_idx;
ALTER TABLE public.asset_records
    DROP CONSTRAINT IF EXISTS asset_records_location_site_fkey,
    DROP CONSTRAINT IF EXISTS asset_records_location_id_fkey,
    DROP CONSTRAINT IF EXISTS asset_records_site_id_fkey;
ALTER TABLE public.asset_records
    DROP COLUMN IF EXISTS location_id,
    DROP COLUMN IF EXISTS site_id;

DROP TABLE IF EXISTS public.asset_moves;
DROP INDEX IF EXISTS public.asset_loans_workspace_id_id_key;

DROP INDEX IF EXISTS public.assets_home_location_idx;
DROP INDEX IF EXISTS public.assets_home_site_idx;
DROP INDEX IF EXISTS public.assets_location_idx;
DROP INDEX IF EXISTS public.assets_site_idx;
ALTER TABLE public.assets
    DROP CONSTRAINT IF EXISTS assets_home_location_site_fkey,
    DROP CONSTRAINT IF EXISTS assets_home_location_id_fkey,
    DROP CONSTRAINT IF EXISTS assets_home_site_id_fkey,
    DROP CONSTRAINT IF EXISTS assets_location_site_fkey,
    DROP CONSTRAINT IF EXISTS assets_location_id_fkey,
    DROP CONSTRAINT IF EXISTS assets_site_id_fkey;
ALTER TABLE public.assets
    DROP COLUMN IF EXISTS home_location_id,
    DROP COLUMN IF EXISTS home_site_id,
    DROP COLUMN IF EXISTS location_id,
    DROP COLUMN IF EXISTS site_id;

SELECT public.address_install_contact_guards();
