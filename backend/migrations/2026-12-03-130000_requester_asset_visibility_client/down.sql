-- A workspace on `client` falls back to `none`, the narrower of the two
-- left, so going back never shows a requester more than they had. The
-- rewrite runs with the audit trigger off: a migration session has no
-- workspace to attribute it to.
ALTER TABLE public.site_settings DISABLE TRIGGER tr_audit_site_settings;
UPDATE public.site_settings
    SET requester_asset_visibility = 'none'
    WHERE requester_asset_visibility = 'client';
ALTER TABLE public.site_settings ENABLE TRIGGER tr_audit_site_settings;
ALTER TABLE public.site_settings
    DROP CONSTRAINT site_settings_requester_asset_visibility_check;
ALTER TABLE public.site_settings
    ADD CONSTRAINT site_settings_requester_asset_visibility_check
        CHECK (requester_asset_visibility IN ('all', 'none'));
