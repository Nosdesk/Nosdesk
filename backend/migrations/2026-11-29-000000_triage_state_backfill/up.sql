-- The inbound pipeline has opened every channel ticket `triage_state =
-- 'untriaged'` since before 1.1.12, and nothing took a ticket out of triage
-- until 1.1.12 (services::triage::on_update). So every email ticket ever
-- received still reads untriaged, and the Triage view and the nav badge
-- would list all of the open ones.
--
-- A ticket someone has handled is marked triaged, as on_update would have
-- marked it: it is assigned, or it has left its workspace's default state,
-- or it is done, cancelled or merged. An unassigned ticket still in the
-- default state really is unhandled and stays untriaged. So does one sitting
-- in a triage-category state, which the Triage view listed before 1.1.12 and
-- still lists.
--
-- The default state is the one workflow_states::default_state picks: the
-- live default, else the first live backlog state, else the first state.
--
-- The backfill writes no sync event. Clients take a fresh snapshot anyway:
-- the sync schema hash covers the migrations directory (backend/build.rs),
-- and a client whose stored hash differs wipes its cache at its next launch.
--
-- Not an edit to any ticket, so neither the audit log nor updated_at sees it
-- (NDX01: a migration session has no workspace for the audit trigger).
ALTER TABLE public.tickets DISABLE TRIGGER tr_audit_tickets;
ALTER TABLE public.tickets DISABLE TRIGGER set_updated_at;
WITH default_state AS (
    SELECT DISTINCT ON (s.workspace_id) s.workspace_id, s.id
      FROM public.workflow_states s
     ORDER BY s.workspace_id,
              CASE
                  WHEN s.archived_at IS NULL AND s.is_default THEN 0
                  WHEN s.archived_at IS NULL AND s.category = 'backlog' THEN 1
                  ELSE 2
              END,
              s.category,
              s.position,
              s.id
)
UPDATE public.tickets t
   SET triage_state = 'triaged'
  FROM public.workflow_states ws
 WHERE ws.id = t.workflow_state_id
   AND t.triage_state = 'untriaged'
   AND (
           ws.category IN ('done', 'cancelled', 'merged')
        OR (
               ws.category <> 'triage'
           AND (
                   t.assignee_uuid IS NOT NULL
                OR t.workflow_state_id IS DISTINCT FROM (
                       SELECT d.id FROM default_state d WHERE d.workspace_id = t.workspace_id
                   )
               )
           )
       );
ALTER TABLE public.tickets ENABLE TRIGGER set_updated_at;
ALTER TABLE public.tickets ENABLE TRIGGER tr_audit_tickets;
