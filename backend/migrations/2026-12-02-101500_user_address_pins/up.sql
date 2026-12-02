-- Address pins (location 1.2, P4): where a person's address sits on the map.
--
-- The column set is the one sites use (P5), so every pinned record reads
-- the same way:
--   latitude, longitude      both or neither, on the globe.
--   geocode_precision        house, street or locality: how close the
--                            geocoder got. NULL for a pin set by hand.
--   geocode_source           the dataset a pin came from, or 'manual' for a
--                            pin set by hand.
--   geocode_place_confirmed  false when the match sits in another suburb or
--                            postcode than the one asked for, or when the
--                            text matched more than one place.
--   geocoded_at              when the pin, or the finding that there is
--                            none, was settled.
--   geocoded_hash            the address hash the pin was settled for. A
--                            pin whose hash differs from the text's describes
--                            other text and is never shown.
--   address_hash             the versioned hash of the normalised address
--                            text (`v1:<sha256>`), as the geocoder service
--                            makes it.
--
-- Nothing here geocodes. The application fills these columns only while
-- location is on for the server (LOCATION_ENABLED) and the workspace's map
-- is on; otherwise it writes none of them.
--
-- Personal location stays out of the audit log: it records that an address,
-- coordinate or hash column changed, never its value, and the address values
-- already logged are removed below.

ALTER TABLE public.user_addresses
    ADD COLUMN latitude                double precision,
    ADD COLUMN longitude               double precision,
    ADD COLUMN geocode_precision       varchar(16)
        CONSTRAINT user_addresses_geocode_precision_check
        CHECK (geocode_precision IN ('house', 'street', 'locality')),
    ADD COLUMN geocode_source          varchar(64),
    ADD COLUMN geocode_place_confirmed boolean,
    ADD COLUMN geocoded_at             timestamptz,
    ADD COLUMN geocoded_hash           varchar(80),
    ADD COLUMN address_hash            varchar(80),
    ADD CONSTRAINT user_addresses_coordinates_check CHECK (
        (latitude IS NULL) = (longitude IS NULL)
        AND (latitude IS NULL OR latitude BETWEEN -90 AND 90)
        AND (longitude IS NULL OR longitude BETWEEN -180 AND 180)
    );

-- The rows the geocode job still has to place: text hashed while the map
-- was on, and not yet settled for that hash.
CREATE INDEX user_addresses_geocode_pending_idx
    ON public.user_addresses (workspace_id, id)
    WHERE address_hash IS NOT NULL AND geocoded_hash IS DISTINCT FROM address_hash;

DROP TRIGGER tr_audit_user_addresses ON public.user_addresses;
CREATE TRIGGER tr_audit_user_addresses AFTER INSERT OR DELETE OR UPDATE ON public.user_addresses
    FOR EACH ROW EXECUTE FUNCTION public.audit_log_trigger(
        'id', 'street', 'city', 'region', 'postal_code', 'country',
        'latitude', 'longitude', 'address_hash', 'geocoded_hash');

UPDATE public.audit_log
   SET before_jsonb = before_jsonb - ARRAY['street', 'city', 'region', 'postal_code', 'country'],
       after_jsonb = after_jsonb - ARRAY['street', 'city', 'region', 'postal_code', 'country']
 WHERE table_name = 'user_addresses'
   AND (before_jsonb ?| ARRAY['street', 'city', 'region', 'postal_code', 'country']
        OR after_jsonb ?| ARRAY['street', 'city', 'region', 'postal_code', 'country']);
