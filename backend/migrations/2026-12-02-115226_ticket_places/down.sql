ALTER TABLE public.sites DROP COLUMN IF EXISTS address_changed_at;
DROP TABLE IF EXISTS public.ticket_places;
SELECT public.address_install_contact_guards();
