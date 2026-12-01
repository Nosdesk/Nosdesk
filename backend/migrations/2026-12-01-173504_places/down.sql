ALTER TABLE public.user_profiles
    DROP CONSTRAINT IF EXISTS user_profiles_location_site_fkey,
    DROP CONSTRAINT IF EXISTS user_profiles_location_id_fkey,
    DROP CONSTRAINT IF EXISTS user_profiles_site_id_fkey;
DROP INDEX IF EXISTS public.user_profiles_location_idx;
DROP INDEX IF EXISTS public.user_profiles_site_idx;
ALTER TABLE public.user_profiles
    DROP COLUMN IF EXISTS location_id,
    DROP COLUMN IF EXISTS site_id;
DROP TABLE IF EXISTS public.site_contacts;
DROP TABLE IF EXISTS public.site_locations;
DROP FUNCTION IF EXISTS public.site_locations_depth_follow();
DROP FUNCTION IF EXISTS public.site_locations_tree_guard();
DROP TABLE IF EXISTS public.sites;
SELECT public.address_install_contact_guards();
