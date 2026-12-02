DROP TRIGGER tr_audit_user_addresses ON public.user_addresses;
CREATE TRIGGER tr_audit_user_addresses AFTER INSERT OR DELETE OR UPDATE ON public.user_addresses
    FOR EACH ROW EXECUTE FUNCTION public.audit_log_trigger('id');

DROP INDEX IF EXISTS public.user_addresses_geocode_pending_idx;

ALTER TABLE public.user_addresses
    DROP CONSTRAINT IF EXISTS user_addresses_coordinates_check,
    DROP COLUMN IF EXISTS address_hash,
    DROP COLUMN IF EXISTS geocoded_hash,
    DROP COLUMN IF EXISTS geocoded_at,
    DROP COLUMN IF EXISTS geocode_place_confirmed,
    DROP COLUMN IF EXISTS geocode_source,
    DROP COLUMN IF EXISTS geocode_precision,
    DROP COLUMN IF EXISTS longitude,
    DROP COLUMN IF EXISTS latitude;

-- The address values removed from the audit log aren't restored.
