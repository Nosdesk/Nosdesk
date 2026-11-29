DROP INDEX IF EXISTS public.tickets_sla_response_scan_idx;
CREATE INDEX tickets_sla_response_scan_idx ON public.tickets
    USING btree (sla_response_target_at)
    WHERE ((sla_response_target_at IS NOT NULL) AND (sla_response_breached_at IS NULL));

DROP INDEX IF EXISTS public.tickets_sla_resolution_scan_idx;
CREATE INDEX tickets_sla_resolution_scan_idx ON public.tickets
    USING btree (sla_resolution_target_at)
    WHERE ((sla_resolution_target_at IS NOT NULL) AND (sla_resolution_breached_at IS NULL));
