ALTER TABLE public.asset_moves DROP CONSTRAINT IF EXISTS asset_moves_standin_id_fkey;
DROP TABLE IF EXISTS public.asset_standins;

SELECT public.address_install_contact_guards();
