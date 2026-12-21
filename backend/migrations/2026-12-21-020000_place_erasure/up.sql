-- Erasing someone's home reaches the names it left behind.
--
-- A move and a stand-in keep the name path of their place ("Jane's home ›
-- Study"), and the app role may not rewrite either: both are append-only.
-- Once the erasure has cut a home to its suburb and renamed it, this
-- function gives every label that named it the home's new name, as the
-- tables' owner. It takes no text: it writes only the current name of a site
-- of the pinned workspace that is a home with no street left, so it can't be
-- used to rewrite a label to anything else.
CREATE FUNCTION public.place_erase_labels(p_site integer) RETURNS bigint
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path = pg_catalog, public
    AS $$
DECLARE
    v_workspace integer := nullif(current_setting('app.workspace_id', true), '')::integer;
    v_name text;
    v_total bigint := 0;
    n bigint;
BEGIN
    SELECT s.name INTO v_name FROM public.sites s
     WHERE s.id = p_site AND s.workspace_id = v_workspace
       AND s.residential AND s.street IS NULL AND s.origin_person_uuid IS NULL;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'only an erased home of the pinned workspace has its labels rewritten'
            USING ERRCODE = 'insufficient_privilege';
    END IF;
    UPDATE public.asset_moves m
       SET from_label = CASE WHEN m.from_site_id = p_site THEN v_name ELSE m.from_label END,
           to_label = CASE WHEN m.to_site_id = p_site THEN v_name ELSE m.to_label END
     WHERE m.workspace_id = v_workspace AND (m.from_site_id = p_site OR m.to_site_id = p_site);
    GET DIAGNOSTICS n = ROW_COUNT;
    v_total := v_total + n;
    UPDATE public.asset_standins t
       SET place_label = v_name
     WHERE t.workspace_id = v_workspace AND t.site_id = p_site;
    GET DIAGNOSTICS n = ROW_COUNT;
    RETURN v_total + n;
END
$$;
ALTER FUNCTION public.place_erase_labels(integer) OWNER TO nosdesk_admin;
REVOKE ALL ON FUNCTION public.place_erase_labels(integer) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION public.place_erase_labels(integer) TO nosdesk_app;

-- The audit trail records that a label changed, never what it said, as it
-- does for a ticket's place: rewriting one would otherwise log the old name.
DROP TRIGGER tr_audit_asset_moves ON public.asset_moves;
CREATE TRIGGER tr_audit_asset_moves AFTER INSERT OR DELETE OR UPDATE ON public.asset_moves
    FOR EACH ROW EXECUTE FUNCTION public.audit_log_trigger('id', 'from_label', 'to_label');
DROP TRIGGER tr_audit_asset_standins ON public.asset_standins;
CREATE TRIGGER tr_audit_asset_standins AFTER INSERT OR DELETE OR UPDATE ON public.asset_standins
    FOR EACH ROW EXECUTE FUNCTION public.audit_log_trigger('id', 'place_label');
UPDATE public.audit_log
   SET before_jsonb = before_jsonb - ARRAY['from_label', 'to_label', 'place_label'],
       after_jsonb = after_jsonb - ARRAY['from_label', 'to_label', 'place_label']
 WHERE table_name IN ('asset_moves', 'asset_standins')
   AND (before_jsonb ?| ARRAY['from_label', 'to_label', 'place_label']
        OR after_jsonb ?| ARRAY['from_label', 'to_label', 'place_label']);
