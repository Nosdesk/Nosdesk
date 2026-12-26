DROP TRIGGER tr_audit_asset_moves ON public.asset_moves;
CREATE TRIGGER tr_audit_asset_moves AFTER INSERT OR DELETE OR UPDATE ON public.asset_moves
    FOR EACH ROW EXECUTE FUNCTION public.audit_log_trigger('id');
DROP TRIGGER tr_audit_asset_standins ON public.asset_standins;
CREATE TRIGGER tr_audit_asset_standins AFTER INSERT OR DELETE OR UPDATE ON public.asset_standins
    FOR EACH ROW EXECUTE FUNCTION public.audit_log_trigger('id');
DROP FUNCTION public.place_erase_labels(integer);
