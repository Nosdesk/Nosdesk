-- SLA times new tickets only when it is turned back on (decision 16), by a
-- rule the engine reads, not by a write to every ticket.
--
-- `workspace_features.on_since`: for an engine, when it was last turned back
-- on after being off. NULL when it never was. For SLA, a ticket created
-- before it is untimed until someone turns its SLA on.
--
-- `tickets.sla_timed_from`: when someone last turned this ticket's SLA on
-- after it was untimed (removed by hand, imported, or created before SLA was
-- turned back on). The ticket is timed again, from then.
--
-- Adding nullable columns rewrites no rows, so no audit trigger fires.
ALTER TABLE public.workspace_features ADD COLUMN on_since timestamptz;
ALTER TABLE public.tickets ADD COLUMN sla_timed_from timestamptz;
