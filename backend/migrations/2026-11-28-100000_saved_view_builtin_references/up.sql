-- Saved ticket views made from a built-in view before saved views named
-- their built-in (`filter.base_view`) hold only a copy of the built-in's
-- filter as it was then. Each copy that matches a built-in's filter, current
-- or from an earlier release, is rewritten to the built-in's current filter
-- and stamped with its id, so every client reads the right filter: one that
-- predates the reference evaluates the stored copy, a current one follows the
-- reference. Only "Save as view" ever wrote a ticket filter, so a stored
-- filter that matches a built-in's is a copy of it.
--
-- `frontend/src/sync/views/savedViewBuiltins.spec.ts` holds each built-in's
-- current filter to the last migration of this kind: a change to a built-in's
-- filter needs a new one, with a row for the old filter. Triage changed
-- before this one shipped, so its old filter (a triage state) is a row here.
--
-- Run once and idempotent: a stamped row is left alone. saved_views has no
-- audit or updated_at trigger, so the repair isn't recorded as an edit.
WITH fingerprints (old_predicate, old_quick, shape_is, shape_not, base_view, predicate, quick_filters) AS (
  VALUES
    ('{"combinator":"AND","children":[]}'::jsonb, '["mine"]'::jsonb, NULL::text, 'agenda'::text, 'my-open', '{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled","merged"]}]}'::jsonb, '["mine"]'::jsonb),
    ('{"combinator":"AND","children":[]}'::jsonb, '["mine"]'::jsonb, 'agenda'::text, NULL::text, 'my-day', '{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled","merged"]}]}'::jsonb, '["mine"]'::jsonb),
    ('{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled"]}]}'::jsonb, '["mine"]'::jsonb, NULL::text, 'agenda'::text, 'my-open', '{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled","merged"]}]}'::jsonb, '["mine"]'::jsonb),
    ('{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled"]}]}'::jsonb, '["mine"]'::jsonb, 'agenda'::text, NULL::text, 'my-day', '{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled","merged"]}]}'::jsonb, '["mine"]'::jsonb),
    ('{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled","merged"]}]}'::jsonb, '["mine"]'::jsonb, NULL::text, 'agenda'::text, 'my-open', '{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled","merged"]}]}'::jsonb, '["mine"]'::jsonb),
    ('{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled","merged"]}]}'::jsonb, '["mine"]'::jsonb, 'agenda'::text, NULL::text, 'my-day', '{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled","merged"]}]}'::jsonb, '["mine"]'::jsonb),
    ('{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled"]}]}'::jsonb, '[]'::jsonb, NULL::text, NULL::text, 'all-active', '{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled","merged"]}]}'::jsonb, '[]'::jsonb),
    ('{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled"]}]}'::jsonb, '["unassigned"]'::jsonb, NULL::text, NULL::text, 'unassigned', '{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled","merged"]}]}'::jsonb, '["unassigned"]'::jsonb),
    ('{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled"]}]}'::jsonb, '["overdue"]'::jsonb, NULL::text, NULL::text, 'overdue', '{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled","merged"]}]}'::jsonb, '["overdue"]'::jsonb),
    ('{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled","merged"]}]}'::jsonb, '[]'::jsonb, NULL::text, NULL::text, 'all-active', '{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled","merged"]}]}'::jsonb, '[]'::jsonb),
    ('{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled","merged"]}]}'::jsonb, '["unassigned"]'::jsonb, NULL::text, NULL::text, 'unassigned', '{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled","merged"]}]}'::jsonb, '["unassigned"]'::jsonb),
    ('{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled","merged"]}]}'::jsonb, '["overdue"]'::jsonb, NULL::text, NULL::text, 'overdue', '{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled","merged"]}]}'::jsonb, '["overdue"]'::jsonb),
    ('{"combinator":"AND","children":[]}'::jsonb, '[]'::jsonb, NULL::text, 'calendar'::text, 'all-tickets', '{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["merged"]}]}'::jsonb, '[]'::jsonb),
    ('{"combinator":"AND","children":[]}'::jsonb, '[]'::jsonb, 'calendar'::text, NULL::text, 'calendar', '{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["merged"]}]}'::jsonb, '[]'::jsonb),
    ('{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["merged"]}]}'::jsonb, '[]'::jsonb, NULL::text, 'calendar'::text, 'all-tickets', '{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["merged"]}]}'::jsonb, '[]'::jsonb),
    ('{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["merged"]}]}'::jsonb, '[]'::jsonb, 'calendar'::text, NULL::text, 'calendar', '{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["merged"]}]}'::jsonb, '[]'::jsonb),
    ('{"combinator":"AND","children":[{"field":"workflow_state.category","op":"eq","value":"triage"}]}'::jsonb, '[]'::jsonb, NULL::text, NULL::text, 'triage', '{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled","merged"]},{"combinator":"OR","children":[{"field":"triage_state","op":"eq","value":"untriaged"},{"combinator":"AND","children":[{"field":"triage_state","op":"is_empty","value":null},{"field":"workflow_state.category","op":"eq","value":"triage"}]}]}]}'::jsonb, '[]'::jsonb),
    ('{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled","merged"]},{"combinator":"OR","children":[{"field":"triage_state","op":"eq","value":"untriaged"},{"combinator":"AND","children":[{"field":"triage_state","op":"is_empty","value":null},{"field":"workflow_state.category","op":"eq","value":"triage"}]}]}]}'::jsonb, '[]'::jsonb, NULL::text, NULL::text, 'triage', '{"combinator":"AND","children":[{"field":"workflow_state.category","op":"not_in","value":["done","cancelled","merged"]},{"combinator":"OR","children":[{"field":"triage_state","op":"eq","value":"untriaged"},{"combinator":"AND","children":[{"field":"triage_state","op":"is_empty","value":null},{"field":"workflow_state.category","op":"eq","value":"triage"}]}]}]}'::jsonb, '[]'::jsonb),
    ('{"combinator":"AND","children":[{"field":"approval_state","op":"eq","value":"pending"}]}'::jsonb, '[]'::jsonb, NULL::text, NULL::text, 'awaiting-approval', '{"combinator":"AND","children":[{"field":"approval_state","op":"eq","value":"pending"}]}'::jsonb, '[]'::jsonb)
)
UPDATE public.saved_views AS v
SET filter = v.filter || jsonb_build_object(
        'predicate', f.predicate,
        'quick_filters', f.quick_filters,
        'base_view', f.base_view
    )
FROM fingerprints AS f
WHERE v.dataset = 'tickets'
  AND NOT (v.filter ? 'base_view')
  AND COALESCE(v.filter ->> 'text_query', '') = ''
  AND v.filter -> 'predicate' = f.old_predicate
  AND v.filter -> 'quick_filters' = f.old_quick
  AND (f.shape_is IS NULL OR v.shape ->> 'type' = f.shape_is)
  AND (f.shape_not IS NULL OR v.shape ->> 'type' IS DISTINCT FROM f.shape_not);
