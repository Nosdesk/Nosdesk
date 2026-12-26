DROP INDEX IF EXISTS public.tickets_client_idx;
ALTER TABLE public.tickets
    DROP CONSTRAINT IF EXISTS tickets_client_id_fkey,
    DROP COLUMN IF EXISTS client_id;

DROP INDEX IF EXISTS public.assets_client_idx;
ALTER TABLE public.assets
    DROP CONSTRAINT IF EXISTS assets_client_id_fkey,
    DROP COLUMN IF EXISTS client_id;

DROP INDEX IF EXISTS public.sites_name_key;
DROP INDEX IF EXISTS public.sites_client_idx;
ALTER TABLE public.sites
    DROP CONSTRAINT IF EXISTS sites_client_id_fkey,
    DROP COLUMN IF EXISTS client_id;
CREATE UNIQUE INDEX sites_name_key
    ON public.sites (workspace_id, lower(name)) WHERE archived_at IS NULL;

DROP INDEX IF EXISTS public.user_profiles_client_idx;
ALTER TABLE public.user_profiles
    DROP CONSTRAINT IF EXISTS user_profiles_client_id_fkey,
    DROP COLUMN IF EXISTS client_source,
    DROP COLUMN IF EXISTS client_id;

DROP TABLE IF EXISTS public.client_domains;
DROP TABLE IF EXISTS public.clients;
SELECT public.address_install_contact_guards();
