-- The audit trail records that an identity column changed, never its value.
--
-- `audit_log_trigger` took the columns to leave out from each trigger's
-- arguments, so only `users.name` was left out and profiles, phones and
-- addresses were snapshotted whole. It now also leaves out every column the
-- data class registry classes `identity` on the table it fires for, and
-- records `<column>_changed` in their place, as it already did for its
-- arguments. A new identity column is left out of the audit trail by the
-- INSERT that classifies it; no trigger changes.
--
-- The registry lists every column that can hold a string, so the identity
-- columns read here are the ones that can name or reach a person. Dates,
-- flags and numbers on an identity table keep their values: they say when
-- and whether, not who.
--
-- Past rows lose the same values, with the same `_changed` flags. Only
-- `audit_log` is updated: no audited table is written, so no audit trigger
-- fires, and `occurred_at` is untouched, so no row moves between partitions.

-- Access and security history is content, so the audit trail keeps it by
-- value: a fixed vocabulary that names no one and says what someone could
-- do, how they signed in, or how far an address is trusted. Left out, the
-- trail could no longer say who was made an admin or which address was
-- proven. They change class before the past rows below are rewritten, so
-- their history keeps its values.
--   users.platform_role, workspace_members.role: the roles granted. The
--     erasure engine still resets platform_role on a tombstone.
--   users.claim_reason: why an account holds its own sign-in. It pairs with
--     claimed_at, which a tombstone keeps too.
--   user_auth_identities.provider_type: how someone signs in.
--   user_emails.email_type, source, standing; person_addresses.holder, kind,
--     source, trust: what an address is, where it came from and how far it
--     is trusted.
--   user_addresses.address_type, source; user_phone_numbers.phone_type,
--     source: the kind of record and where it came from.
--   notification_preferences.channel, frequency: how someone is told.
UPDATE public.data_class_column_entries SET class = 'content'
WHERE (table_name, column_name) IN (
    ('users', 'platform_role'),
    ('users', 'claim_reason'),
    ('workspace_members', 'role'),
    ('user_auth_identities', 'provider_type'),
    ('user_emails', 'email_type'),
    ('user_emails', 'source'),
    ('user_emails', 'standing'),
    ('person_addresses', 'holder'),
    ('person_addresses', 'kind'),
    ('person_addresses', 'source'),
    ('person_addresses', 'trust'),
    ('user_addresses', 'address_type'),
    ('user_addresses', 'source'),
    ('user_phone_numbers', 'phone_type'),
    ('user_phone_numbers', 'source'),
    ('notification_preferences', 'channel'),
    ('notification_preferences', 'frequency')
);

-- The identity columns of `tbl`, for the trigger. SECURITY DEFINER so every
-- role that writes an audited table can read the registry.
CREATE FUNCTION public.audit_identity_columns(tbl text) RETURNS text[]
    LANGUAGE sql STABLE SECURITY DEFINER
    SET search_path = pg_catalog, public
    AS $$
    SELECT COALESCE(array_agg(column_name ORDER BY column_name), ARRAY[]::text[])
    FROM public.data_class_column_entries
    WHERE table_name = tbl AND class = 'identity'
$$;
ALTER FUNCTION public.audit_identity_columns(text) OWNER TO nosdesk_admin;
REVOKE ALL ON FUNCTION public.audit_identity_columns(text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION public.audit_identity_columns(text) TO nosdesk_app;

CREATE OR REPLACE FUNCTION public.audit_log_trigger() RETURNS trigger
    LANGUAGE plpgsql
    AS $_$
DECLARE
    actor    UUID := NULLIF(current_setting('app.actor_uuid', true), '')::UUID;
    corr     UUID := NULLIF(current_setting('app.correlation_id', true), '')::UUID;
    pk       TEXT;
    excluded TEXT[];
    col      TEXT;
    i        INT;
    old_j    JSONB;
    new_j    JSONB;
    before_j JSONB;
    after_j  JSONB;
BEGIN
    -- D5: suppress audit capture for writes made inside an audit-read
    -- transaction. Reads de-duplicate to the single data.audit.read
    -- event the handler emits via emit::record (a different table).
    IF current_setting('nosdesk.in_audit_read', true) = 'true' THEN
        RETURN COALESCE(NEW, OLD);
    END IF;

    -- Layer 2: refuse to write an audit row with no workspace context.
    -- audit_log.workspace_id defaults from this GUC and is NOT NULL, so
    -- an unset GUC would otherwise surface as an opaque NOT NULL
    -- violation. Name the remedy in the message.
    IF NULLIF(current_setting('app.workspace_id', true), '') IS NULL THEN
        RAISE EXCEPTION
            'audit context missing for %.%: wrap the write in with_actor_context() or with_actor_bypass_context()',
            TG_TABLE_NAME, TG_OP
            USING ERRCODE = 'NDX01';
    END IF;

    -- The columns recorded as changed but never valued: the table's
    -- identity columns from the data class registry, and the trigger's
    -- own arguments (TG_ARGV is 0-based; index 0 is the PK column, 1..N-1
    -- are credentials and other values to leave out).
    excluded := public.audit_identity_columns(TG_TABLE_NAME);
    IF TG_NARGS > 1 THEN
        FOR i IN 1 .. (TG_NARGS - 1) LOOP
            IF NOT TG_ARGV[i] = ANY (excluded) THEN
                excluded := array_append(excluded, TG_ARGV[i]);
            END IF;
        END LOOP;
    END IF;

    IF TG_OP = 'INSERT' THEN
        EXECUTE format('SELECT ($1).%I::TEXT', TG_ARGV[0]) INTO pk USING NEW;
        new_j := to_jsonb(NEW);
        after_j := new_j - excluded;
        FOREACH col IN ARRAY excluded LOOP
            CONTINUE WHEN NOT new_j ? col;
            -- `->>` yields SQL NULL for a JSON-null / absent value
            -- (unlike `->`, which returns the JSONB value 'null'), so
            -- this reads as "a non-null value was provided".
            after_j := after_j
                || jsonb_build_object(col || '_changed', (new_j ->> col) IS NOT NULL);
        END LOOP;
        INSERT INTO audit_log (table_name, pk_text, op, after_jsonb, actor_uuid, correlation_id)
        VALUES (TG_TABLE_NAME, pk, 'I', after_j, actor, corr);
        RETURN NEW;

    ELSIF TG_OP = 'UPDATE' THEN
        EXECUTE format('SELECT ($1).%I::TEXT', TG_ARGV[0]) INTO pk USING NEW;
        old_j := to_jsonb(OLD);
        new_j := to_jsonb(NEW);
        before_j := old_j - excluded;
        after_j := new_j - excluded;
        FOREACH col IN ARRAY excluded LOOP
            CONTINUE WHEN NOT new_j ? col;
            after_j := after_j
                || jsonb_build_object(col || '_changed', (old_j -> col) IS DISTINCT FROM (new_j -> col));
        END LOOP;
        INSERT INTO audit_log (table_name, pk_text, op, before_jsonb, after_jsonb, changed_cols, actor_uuid, correlation_id)
        VALUES (
            TG_TABLE_NAME,
            pk,
            'U',
            before_j,
            after_j,
            -- changed_cols is computed from the full rows so an excluded
            -- column that changed is still named here (just not valued).
            ARRAY(
                SELECT k FROM jsonb_each(new_j) e1(k, v1)
                WHERE new_j -> e1.k IS DISTINCT FROM old_j -> e1.k
            ),
            actor,
            corr
        );
        RETURN NEW;

    ELSE
        EXECUTE format('SELECT ($1).%I::TEXT', TG_ARGV[0]) INTO pk USING OLD;
        old_j := to_jsonb(OLD);
        before_j := old_j - excluded;
        FOREACH col IN ARRAY excluded LOOP
            CONTINUE WHEN NOT old_j ? col;
            -- `->>` (not `->`) so a JSON-null column reads as "had no
            -- value", matching the INSERT branch.
            before_j := before_j
                || jsonb_build_object(col || '_changed', (old_j ->> col) IS NOT NULL);
        END LOOP;
        INSERT INTO audit_log (table_name, pk_text, op, before_jsonb, actor_uuid, correlation_id)
        VALUES (TG_TABLE_NAME, pk, 'D', before_j, actor, corr);
        RETURN OLD;
    END IF;
END;
$_$;

-- Past rows: each identity value goes, and its `_changed` flag takes its
-- place as the trigger would have written it. A row already without the
-- value is left alone.
DO $$
DECLARE
    t     record;
    col   text;
BEGIN
    FOR t IN
        SELECT table_name, array_agg(column_name) AS cols
        FROM public.data_class_column_entries
        WHERE class = 'identity'
        GROUP BY table_name
    LOOP
        FOREACH col IN ARRAY t.cols LOOP
            UPDATE public.audit_log a
            SET before_jsonb = CASE WHEN a.before_jsonb ? col THEN
                                   (a.before_jsonb - col)
                                   || CASE WHEN a.op = 'D' THEN
                                          jsonb_build_object(col || '_changed', (a.before_jsonb ->> col) IS NOT NULL)
                                      ELSE '{}'::jsonb END
                               ELSE a.before_jsonb END,
                after_jsonb = CASE WHEN a.after_jsonb ? col THEN
                                  (a.after_jsonb - col)
                                  || jsonb_build_object(
                                         col || '_changed',
                                         CASE WHEN a.op = 'U' THEN
                                             (a.before_jsonb -> col) IS DISTINCT FROM (a.after_jsonb -> col)
                                         ELSE (a.after_jsonb ->> col) IS NOT NULL END)
                              ELSE a.after_jsonb END
            WHERE a.table_name = t.table_name
              AND (a.before_jsonb ? col OR a.after_jsonb ? col);
        END LOOP;
    END LOOP;
END
$$;
