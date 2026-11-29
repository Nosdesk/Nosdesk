-- The breach sweep's candidates (`services::scheduled_jobs::scan_timer`):
-- a passed target, no breach in the ticket's current spell (no mark, or one
-- from before its SLA was last turned on) and SLA not removed from the
-- ticket. Each index's condition is the scan's, so the scan walks it in
-- target order under its LIMIT instead of reading the table.
DROP INDEX IF EXISTS public.tickets_sla_response_scan_idx;
CREATE INDEX tickets_sla_response_scan_idx ON public.tickets
    USING btree (sla_response_target_at)
    WHERE sla_response_target_at IS NOT NULL
      AND (sla_response_breached_at IS NULL OR sla_response_breached_at < sla_timed_from)
      AND sla_override <> 'none';

DROP INDEX IF EXISTS public.tickets_sla_resolution_scan_idx;
CREATE INDEX tickets_sla_resolution_scan_idx ON public.tickets
    USING btree (sla_resolution_target_at)
    WHERE sla_resolution_target_at IS NOT NULL
      AND (sla_resolution_breached_at IS NULL OR sla_resolution_breached_at < sla_timed_from)
      AND sla_override <> 'none';
