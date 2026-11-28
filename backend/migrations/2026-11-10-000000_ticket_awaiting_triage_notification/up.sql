-- A new request waiting for triage pages the workspace's staff
-- (services::triage). In-app and email by default; push defaults on in code
-- (PUSH_DEFAULT_TYPES). Interrupts: someone needs to pick it up.
--
-- Shipped in 1.1.12, so its version sorts before every migration main added
-- after v1.1.11, and idempotent, so a database that has it from either line
-- keeps one row. The id comes from the sequence (14 on a database at 1.1.11).
SELECT pg_catalog.setval(
  'public.notification_types_id_seq',
  (SELECT max(id) FROM public.notification_types),
  true
);
INSERT INTO public.notification_types (code, name, description, category, default_channels, interrupts)
SELECT 'ticket_awaiting_triage', 'New Request', 'When a new request comes in and nobody is assigned yet', 'ticket', '["in_app", "email"]', true
WHERE NOT EXISTS (
  SELECT 1 FROM public.notification_types WHERE code = 'ticket_awaiting_triage'
);
