-- Erasure in place: a contact's row becomes a tombstone, their identity rows
-- and traces go, and the workspace keeps a ledger entry and a certificate.
--
-- `users.erased_at` marks the tombstone: `name` is empty, every other
-- identity column holds its default, and the row stays so every key that
-- names the person still resolves (comments, tickets, history). Once set,
-- the row no longer changes, and nothing new may name the person in a table
-- that holds who they are or how they sign in.

ALTER TABLE public.users ADD COLUMN erased_at timestamptz;

-- ============ Whose row it is ============
-- The registry says which columns of an identity or trace table name the
-- person the row belongs to: the rows an erasure deletes. A column that only
-- records who did something (`created_by`, `added_by`) is a key the erasure
-- leaves alone. `tests/it/data_class_registry.rs` checks that every
-- identity or trace table with a column that cascades from `users` names it
-- here.
ALTER TABLE public.data_class_table_entries ADD COLUMN subject text[];
ALTER TABLE public.data_class_table_entries
    ADD CONSTRAINT data_class_table_entries_subject_check
    CHECK (subject IS NULL OR class IN ('identity', 'trace'));

UPDATE public.data_class_table_entries SET subject = ARRAY['user_uuid']
WHERE table_name IN (
    'documentation_starred_pages', 'documentation_subscriptions', 'notification_preferences',
    'passkey_credentials', 'person_addresses', 'user_addresses', 'user_auth_identities',
    'user_emails', 'user_groups', 'user_phone_numbers', 'user_preferences', 'user_profiles',
    'user_recovery_codes', 'workspace_members',
    'active_sessions', 'api_tokens', 'bug_reports', 'credential_epochs', 'csp_reports',
    'notification_rate_limits', 'refresh_tokens', 'reset_tokens', 'search_query_log',
    'security_events', 'user_push_devices', 'user_ticket_views');
UPDATE public.data_class_table_entries SET subject = ARRAY['account_uuid', 'contact_uuid']
WHERE table_name = 'absorb_pending';
UPDATE public.data_class_table_entries SET subject = ARRAY['claimant_uuid', 'holder_uuid']
WHERE table_name = 'address_claim_log';

-- `(table, column)` for every subject column, for the erasure to walk.
CREATE FUNCTION public.data_class_subjects() RETURNS TABLE (table_name text, column_name text, class text)
    LANGUAGE sql STABLE
    SET search_path = pg_catalog, public
    AS $$
    SELECT t.table_name, s.column_name, t.class
    FROM public.data_class_table_entries t, unnest(t.subject) AS s(column_name)
    ORDER BY 1, 2
$$;
ALTER FUNCTION public.data_class_subjects() OWNER TO nosdesk_admin;

-- ============ The tombstone holds ============
-- An erased row changes no more (only `updated_at` may move) and is never
-- brought back. It may still be deleted with its workspace.
CREATE FUNCTION public.users_erased_guard() RETURNS trigger
    LANGUAGE plpgsql
    SET search_path = pg_catalog, public
    AS $$
BEGIN
    IF OLD.erased_at IS NULL THEN
        RETURN NEW;
    END IF;
    IF (to_jsonb(NEW) - 'updated_at') IS DISTINCT FROM (to_jsonb(OLD) - 'updated_at') THEN
        RAISE EXCEPTION 'person % was erased; their row no longer changes', OLD.uuid
            USING ERRCODE = 'check_violation', CONSTRAINT = 'person_erased';
    END IF;
    RETURN NEW;
END
$$;
ALTER FUNCTION public.users_erased_guard() OWNER TO nosdesk_admin;
CREATE TRIGGER users_erased_guard BEFORE UPDATE ON public.users
    FOR EACH ROW EXECUTE FUNCTION public.users_erased_guard();

-- No new address, sign-in identity, profile, membership or session for an
-- erased person: every identity table's subject columns, and the trace tables
-- a sign-in writes.
CREATE FUNCTION public.refuse_erased_person() RETURNS trigger
    LANGUAGE plpgsql
    SET search_path = pg_catalog, public
    AS $$
DECLARE
    v_col text;
    v_val uuid;
BEGIN
    FOREACH v_col IN ARRAY TG_ARGV LOOP
        EXECUTE format('SELECT ($1).%I', v_col) INTO v_val USING NEW;
        IF v_val IS NOT NULL
           AND EXISTS (SELECT 1 FROM public.users u WHERE u.uuid = v_val AND u.erased_at IS NOT NULL) THEN
            RAISE EXCEPTION '%.% names an erased person', TG_TABLE_NAME, v_col
                USING ERRCODE = 'check_violation', CONSTRAINT = 'person_erased';
        END IF;
    END LOOP;
    RETURN NEW;
END
$$;
ALTER FUNCTION public.refuse_erased_person() OWNER TO nosdesk_admin;

-- The tables the guard covers. A migration that adds an identity table or
-- changes a subject runs it again; `tests/it/data_class_registry.rs` checks
-- the coverage.
CREATE FUNCTION public.person_install_erased_guards() RETURNS void
    LANGUAGE plpgsql
    SET search_path = pg_catalog, public
    AS $$
DECLARE
    t record;
BEGIN
    FOR t IN
        SELECT e.table_name, e.subject
        FROM public.data_class_table_entries e
        WHERE e.subject IS NOT NULL
          AND (e.class = 'identity'
               OR e.table_name IN ('active_sessions', 'api_tokens', 'refresh_tokens',
                                   'reset_tokens', 'user_push_devices'))
    LOOP
        EXECUTE format('DROP TRIGGER IF EXISTS refuse_erased_person ON public.%I', t.table_name);
        EXECUTE format(
            'CREATE TRIGGER refuse_erased_person BEFORE INSERT OR UPDATE OF %s ON public.%I '
            'FOR EACH ROW EXECUTE FUNCTION public.refuse_erased_person(%s)',
            (SELECT string_agg(quote_ident(c), ', ') FROM unnest(t.subject) AS c),
            t.table_name,
            (SELECT string_agg(quote_literal(c), ', ') FROM unnest(t.subject) AS c));
    END LOOP;
END
$$;
ALTER FUNCTION public.person_install_erased_guards() OWNER TO nosdesk_admin;
SELECT public.person_install_erased_guards();

-- ============ What happens to the tickets they requested ============
-- `keep`: the tickets stay, their requester shown as an erased person.
-- `delete`: they go with the person.
ALTER TABLE public.site_settings
    ADD COLUMN erasure_requested_tickets text NOT NULL DEFAULT 'keep'
    CONSTRAINT site_settings_erasure_requested_tickets_check
    CHECK (erasure_requested_tickets IN ('keep', 'delete'));
INSERT INTO public.data_class_column_entries (table_name, column_name, class) VALUES
    ('site_settings', 'erasure_requested_tickets', 'content'),
    ('data_class_table_entries', 'subject', 'content');

-- ============ Holds ============
-- A workspace keeps a person it must not erase yet (a dispute, a legal
-- hold). The erasure refuses a held person.
CREATE TABLE public.person_holds (
    workspace_id integer     NOT NULL
                 DEFAULT (NULLIF(current_setting('app.workspace_id', true), ''))::integer
                 REFERENCES public.workspaces(id) ON DELETE CASCADE,
    user_uuid    uuid        NOT NULL REFERENCES public.users(uuid) ON DELETE CASCADE,
    reason       text        NOT NULL CHECK (length(reason) BETWEEN 1 AND 500),
    placed_by    uuid        REFERENCES public.users(uuid) ON DELETE SET NULL,
    placed_at    timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (workspace_id, user_uuid)
);
ALTER TABLE public.person_holds OWNER TO nosdesk_admin;
ALTER TABLE public.person_holds ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.person_holds FORCE ROW LEVEL SECURITY;
CREATE POLICY person_holds_workspace_isolation ON public.person_holds
    USING (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer)
    WITH CHECK (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer);
GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE public.person_holds TO nosdesk_app;
CREATE TRIGGER tr_audit_person_holds AFTER INSERT OR DELETE OR UPDATE
    ON public.person_holds
    FOR EACH ROW EXECUTE FUNCTION public.audit_log_trigger('user_uuid');

-- A tombstone arriving whole (a workspace import) gets no preferences row:
-- it has no preferences, and the guard above refuses one.
CREATE OR REPLACE FUNCTION public.auto_create_user_preferences() RETURNS trigger
    LANGUAGE plpgsql
    AS $$
BEGIN
    IF NEW.erased_at IS NOT NULL THEN
        RETURN NEW;
    END IF;
    INSERT INTO user_preferences (user_uuid)
    VALUES (NEW.uuid)
    ON CONFLICT (user_uuid) DO NOTHING;
    RETURN NEW;
END;
$$;

-- ============ The ledger ============
-- One row per erasure: who (the uuid, while it is needed to replay the
-- erasure after a restore or to recognise the person in an import), keyed
-- hashes of their addresses, the scope, the basis, who actioned it, the
-- engine version, counts and the certificate. No identity. The uuid and the
-- hashes are cleared at `keys_expire_at`; the rest stays as the workspace's
-- record. Not audited: the audit row would copy the hashes.
CREATE TABLE public.erasure_ledger (
    id             bigserial   PRIMARY KEY,
    workspace_id   integer     NOT NULL
                   DEFAULT (NULLIF(current_setting('app.workspace_id', true), ''))::integer
                   REFERENCES public.workspaces(id) ON DELETE CASCADE,
    person_uuid    uuid        REFERENCES public.users(uuid) ON DELETE SET NULL,
    scope          text        NOT NULL CHECK (scope IN ('workspace')),
    basis          text        NOT NULL CHECK (basis IN ('workspace_action', 'retention')),
    actor_uuid     uuid        REFERENCES public.users(uuid) ON DELETE SET NULL,
    erased_at      timestamptz NOT NULL DEFAULT now(),
    engine_version integer     NOT NULL,
    address_hashes text[],
    -- Which ledger key made the hashes, so a later key can sit beside it.
    key_id         text        NOT NULL CHECK (key_id ~ '^v[0-9]+$'),
    certificate    jsonb       NOT NULL,
    keys_expire_at timestamptz NOT NULL,
    -- What is left to do after the erasure commits: the files and search
    -- documents to delete. Cleared, with `cleaned_at` set, once done; a
    -- scheduled job retries any row still holding it.
    cleanup        jsonb,
    cleaned_at     timestamptz
);
ALTER TABLE public.erasure_ledger OWNER TO nosdesk_admin;
CREATE INDEX erasure_ledger_workspace_erased_at ON public.erasure_ledger (workspace_id, erased_at DESC);
CREATE INDEX erasure_ledger_keys_expire_at ON public.erasure_ledger (keys_expire_at)
    WHERE person_uuid IS NOT NULL OR address_hashes IS NOT NULL;
CREATE INDEX erasure_ledger_cleanup_pending ON public.erasure_ledger (erased_at)
    WHERE cleaned_at IS NULL;
ALTER TABLE public.erasure_ledger ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.erasure_ledger FORCE ROW LEVEL SECURITY;
CREATE POLICY erasure_ledger_workspace_isolation ON public.erasure_ledger
    USING (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer)
    WITH CHECK (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer);
GRANT SELECT, INSERT, UPDATE ON TABLE public.erasure_ledger TO nosdesk_app;
GRANT USAGE ON SEQUENCE public.erasure_ledger_id_seq TO nosdesk_app;

INSERT INTO public.data_class_table_entries (table_name, class) VALUES
    ('erasure_ledger', 'content'),
    ('person_holds', 'content');
INSERT INTO public.data_class_column_entries (table_name, column_name, class) VALUES
    ('erasure_ledger', 'scope', 'content'),
    ('erasure_ledger', 'basis', 'content'),
    ('erasure_ledger', 'address_hashes', 'identity'),
    ('erasure_ledger', 'certificate', 'content'),
    ('erasure_ledger', 'key_id', 'content'),
    ('erasure_ledger', 'cleanup', 'content'),
    ('person_holds', 'reason', 'content');

-- The new user columns keep a contact home, like every other.
SELECT public.address_install_contact_guards();

-- ============ Rows the app may not delete ============
-- A few subject tables are append-only for the app role (the address claim
-- log). The engine deletes a contact's rows there through this function, as
-- the owner, and only for a contact of the workspace the connection is
-- pinned to: the engine has already refused anyone else.
CREATE FUNCTION public.person_erase_withheld_rows(p_person uuid)
    RETURNS TABLE (class text, deleted bigint)
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path = pg_catalog, public
    AS $$
DECLARE
    s record;
    n bigint;
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM public.users u
        WHERE u.uuid = p_person AND u.claimed_at IS NULL
          AND u.home_workspace_id = nullif(current_setting('app.workspace_id', true), '')::int
    ) THEN
        RAISE EXCEPTION 'only a contact of the pinned workspace is erased here'
            USING ERRCODE = 'insufficient_privilege';
    END IF;
    FOR s IN
        SELECT d.table_name, d.column_name, d.class AS cls
        FROM public.data_class_subjects() d
        WHERE NOT has_table_privilege('nosdesk_app', 'public.' || quote_ident(d.table_name), 'DELETE')
    LOOP
        EXECUTE format('DELETE FROM public.%I WHERE %I = $1', s.table_name, s.column_name)
            USING p_person;
        GET DIAGNOSTICS n = ROW_COUNT;
        class := s.cls;
        deleted := n;
        RETURN NEXT;
    END LOOP;
END
$$;
ALTER FUNCTION public.person_erase_withheld_rows(uuid) OWNER TO nosdesk_admin;
REVOKE ALL ON FUNCTION public.person_erase_withheld_rows(uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION public.person_erase_withheld_rows(uuid) TO nosdesk_app;
