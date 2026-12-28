-- Requester asset visibility gains `client` (location 1.2, P16): a requester
-- sees the assets their client owns (`assets.client_id`), and no other. The
-- check is replaced, not the column, so no row is rewritten and the
-- site_settings audit trigger doesn't fire.
ALTER TABLE public.site_settings
    DROP CONSTRAINT site_settings_requester_asset_visibility_check;
ALTER TABLE public.site_settings
    ADD CONSTRAINT site_settings_requester_asset_visibility_check
        CHECK (requester_asset_visibility IN ('all', 'client', 'none'));
