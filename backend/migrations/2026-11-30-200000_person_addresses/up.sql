-- Contacts, accounts and what one workspace knows about an address.
--
-- Every person is one of two kinds:
--   contact  a person one workspace knows (`home_workspace_id` set,
--            `claimed_at` NULL). It exists only in its home: its addresses
--            are its home's `person_addresses`, it is seated only there and
--            only as a requester, and every reference to it is a row of its
--            home. It holds no global address, identity, password, passkey or
--            platform role.
--   account  someone's own identity (`claimed_at` and `claim_reason` set, no
--            home): a global identity, a password, a passkey, a staff seat, a
--            platform role, or a recorded legacy reason.
-- An insert pinned to a workspace that names no claim makes a contact there;
-- an unpinned insert with no claim fails. A contact becomes an account in
-- place (`address_promote`), never the other way, except slice 2's split of a
-- legacy multi-workspace account.
--
-- `person_addresses` holds what one workspace knows: one party per address
-- per workspace (a person, or the workspace itself for its own addresses),
-- with a workspace-local trust and at most one mail address per person. An
-- account's own trusted primary address is mirrored into each workspace where
-- it holds a seat (`kind = 'own'`) by `person_addresses_sync_own`, which every
-- write that could change it reaches through a trigger.
--
-- The backfill never fails on data and deletes nothing it hasn't copied: a
-- contact's `user_emails` rows move to its home's `person_addresses`, and
-- every case it can't settle is logged to `address_migration_review`.

-- ============ Review log: room for the cases this migration logs ============
ALTER TABLE public.address_migration_review
    DROP CONSTRAINT address_migration_review_action_check,
    ADD CONSTRAINT address_migration_review_action_check CHECK (action IN (
        'collapsed', 'demoted_deleted', 'demoted_conflict',
        -- slice 1b
        'orphan', 'legacy_multi_workspace', 'workspace_duplicate',
        'ours_took_address', 'graph_identity_unscoped', 'address_moved',
        'address_kept_by_shared_contact')),
    ALTER COLUMN user_email_id DROP NOT NULL,
    ALTER COLUMN email DROP NOT NULL,
    ALTER COLUMN email_key DROP NOT NULL,
    ALTER COLUMN standing_before DROP NOT NULL,
    ALTER COLUMN row_data DROP NOT NULL,
    ADD COLUMN workspace_id integer;

-- The same log for what `person_addresses_sync_own` settles at run time.
GRANT INSERT ON TABLE public.address_migration_review TO nosdesk_app;
GRANT USAGE ON SEQUENCE public.address_migration_review_id_seq TO nosdesk_app;

-- Keep timestamps and audit out of the backfill: kinds and addresses are new,
-- not edits, and nothing here runs pinned to a workspace.
ALTER TABLE public.users DISABLE TRIGGER tr_audit_users;
ALTER TABLE public.users DISABLE TRIGGER set_updated_at;
ALTER TABLE public.workspace_members DISABLE TRIGGER tr_audit_workspace_members;
ALTER TABLE public.user_auth_identities DISABLE TRIGGER set_updated_at;

-- ============ Who is a person where ============
-- User columns with no foreign key that still name a person
-- (`workspace_archive::plan::USER_REFERENCES_WITHOUT_FK`, plus the import's
-- created people). Keep in step with that list.
CREATE FUNCTION public.address_loose_user_columns() RETURNS TABLE (table_name text, column_name text)
    LANGUAGE sql IMMUTABLE
    AS $$
    VALUES ('article_content_revisions', 'contributed_by'),
           ('outbound_emails', 'skip_if_seen_by'),
           ('ticket_merges', 'merged_by_user_uuid'),
           ('ticket_watchers', 'added_by'),
           ('workspace_import_jobs', 'created_people'),
           ('workspace_export_jobs', 'requested_by')
$$;

-- Every user column of a workspace table: a uuid or uuid[] column with a
-- foreign key to `users`, or a loose one, on a table (not a partition) with a
-- `workspace_id`. The identity, seat and address tables keep their own rules.
CREATE FUNCTION public.address_user_columns() RETURNS TABLE (table_name text, column_name text)
    LANGUAGE sql STABLE
    SET search_path = pg_catalog, public
    AS $$
    WITH wt AS (
        SELECT c.oid, c.relname::text AS relname
        FROM pg_class c
        WHERE c.relnamespace = 'public'::regnamespace
          AND c.relkind IN ('r', 'p') AND NOT c.relispartition
          AND EXISTS (SELECT 1 FROM pg_attribute a WHERE a.attrelid = c.oid
                      AND a.attname = 'workspace_id' AND NOT a.attisdropped)
          AND c.relname NOT IN ('user_auth_identities', 'workspace_members',
                                'person_addresses', 'absorb_pending')
    )
    SELECT wt.relname, a.attname::text
    FROM wt
    JOIN pg_attribute a ON a.attrelid = wt.oid AND a.attnum > 0 AND NOT a.attisdropped
    WHERE a.atttypid IN ('uuid'::regtype, 'uuid[]'::regtype)
      AND (EXISTS (SELECT 1 FROM pg_constraint k
                   WHERE k.conrelid = wt.oid AND k.contype = 'f'
                     AND k.confrelid = 'public.users'::regclass
                     AND a.attnum = ANY (k.conkey))
           OR (wt.relname, a.attname::text) IN (SELECT * FROM public.address_loose_user_columns()))
    ORDER BY 1, 2
$$;

-- The workspaces whose rows name each person: every user column of a
-- workspace table (the columns the contact reference guard below covers),
-- seats, and workspace-scoped sign-in identities. One definition with the
-- guard, so a contact this migration makes is named by no other workspace's
-- row.
CREATE TEMP TABLE person_workspaces_all (workspace_id integer, uid uuid) ON COMMIT DROP;
DO $$
DECLARE
    c record;
    v_array boolean;
BEGIN
    FOR c IN SELECT table_name, column_name FROM public.address_user_columns() LOOP
        SELECT a.atttypid = 'uuid[]'::regtype INTO v_array
        FROM pg_attribute a
        WHERE a.attrelid = ('public.' || quote_ident(c.table_name))::regclass
          AND a.attname = c.column_name;
        IF v_array THEN
            EXECUTE format(
                'INSERT INTO person_workspaces_all SELECT t.workspace_id, x '
                'FROM public.%I t, unnest(t.%I) AS x '
                'WHERE t.workspace_id IS NOT NULL AND x IS NOT NULL',
                c.table_name, c.column_name);
        ELSE
            EXECUTE format(
                'INSERT INTO person_workspaces_all SELECT workspace_id, %I FROM public.%I '
                'WHERE workspace_id IS NOT NULL AND %I IS NOT NULL',
                c.column_name, c.table_name, c.column_name);
        END IF;
    END LOOP;
END
$$;
INSERT INTO person_workspaces_all
SELECT workspace_id, user_uuid FROM public.workspace_members;
INSERT INTO person_workspaces_all
SELECT workspace_id, user_uuid FROM public.user_auth_identities WHERE workspace_id IS NOT NULL;
CREATE TEMP TABLE person_workspaces ON COMMIT DROP AS
SELECT DISTINCT workspace_id, uid FROM person_workspaces_all
WHERE EXISTS (SELECT 1 FROM public.workspaces w WHERE w.id = workspace_id);
CREATE INDEX ON person_workspaces (uid);

-- ============ Account reasons held by identities ============
-- One definition, read by the backfill below and by `account_has_reason`:
-- a global identity is any identity with no workspace but `local` (a
-- deployment's OIDC or Microsoft sign-in, the control plane's issuer), and a
-- password is a global `local` identity with a hash. Run before the Graph
-- step, so it reads the identities as they stand when it is called.
CREATE FUNCTION public.has_global_identity(p_user uuid) RETURNS boolean
    LANGUAGE sql STABLE SECURITY DEFINER
    SET search_path = pg_catalog, public
    AS $$
    SELECT EXISTS (SELECT 1 FROM public.user_auth_identities i
                   WHERE i.user_uuid = p_user AND i.workspace_id IS NULL
                     AND i.provider_type <> 'local')
$$;
CREATE FUNCTION public.has_local_password(p_user uuid) RETURNS boolean
    LANGUAGE sql STABLE SECURITY DEFINER
    SET search_path = pg_catalog, public
    AS $$
    SELECT EXISTS (SELECT 1 FROM public.user_auth_identities i
                   WHERE i.user_uuid = p_user AND i.workspace_id IS NULL
                     AND i.provider_type = 'local' AND i.password_hash IS NOT NULL)
$$;
ALTER FUNCTION public.has_global_identity(uuid) OWNER TO nosdesk_admin;
ALTER FUNCTION public.has_local_password(uuid) OWNER TO nosdesk_admin;
REVOKE ALL ON FUNCTION public.has_global_identity(uuid) FROM PUBLIC;
REVOKE ALL ON FUNCTION public.has_local_password(uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION public.has_global_identity(uuid), public.has_local_password(uuid)
    TO nosdesk_app, nosdesk_admin, nosdesk_address_gate;

-- ============ Microsoft identities: sign-in stays, the directory's moves ============
-- Microsoft sign-in (self-hosted) and Graph directory sync both wrote
-- `microsoft` identities with no workspace. A sign-in identity stays global:
-- it is how the person signs in and steps up, and an account reason. A
-- directory's moves to the workspace whose sync wrote it.
--
-- A row is a sign-in identity when the sign-in path wrote it (only that path
-- sets a hash on one), or when its holder is an account for another reason
-- (a staff seat, a password, a passkey, a platform role, another global
-- identity): Graph matched those people's rows to their sign-in, and their
-- Microsoft sign-in and step-up read the row where it is. The directory then
-- records its own scoped identity on its next sync.
--
-- Any other row is the directory's: it moves to the person's only workspace,
-- else the only one where they hold a seat. One that can't be placed (a
-- person of several workspaces, or one whose workspace holds a scoped row
-- for the same Microsoft id already) stays global and is logged; it is then
-- that person's account reason, as any global identity is.
CREATE TEMP TABLE graph_identity_home ON COMMIT DROP AS
SELECT i.id, i.user_uuid,
       (i.password_hash IS NOT NULL
        OR EXISTS (SELECT 1 FROM public.user_auth_identities o
                   WHERE o.user_uuid = i.user_uuid AND o.workspace_id IS NULL
                     AND o.provider_type NOT IN ('local', 'microsoft'))
        OR public.has_local_password(i.user_uuid)
        OR EXISTS (SELECT 1 FROM public.passkey_credentials p WHERE p.user_uuid = i.user_uuid)
        OR EXISTS (SELECT 1 FROM public.users u
                   WHERE u.uuid = i.user_uuid AND u.platform_role <> 'user')
        OR EXISTS (SELECT 1 FROM public.workspace_members m
                   WHERE m.user_uuid = i.user_uuid AND m.role IN ('owner', 'admin', 'agent')))
           AS sign_in,
       CASE
           WHEN (SELECT count(*) FROM person_workspaces pw WHERE pw.uid = i.user_uuid) = 1
               THEN (SELECT pw.workspace_id FROM person_workspaces pw WHERE pw.uid = i.user_uuid)
           WHEN (SELECT count(*) FROM public.workspace_members m WHERE m.user_uuid = i.user_uuid) = 1
               THEN (SELECT m.workspace_id FROM public.workspace_members m WHERE m.user_uuid = i.user_uuid)
       END AS workspace_id
FROM public.user_auth_identities i
WHERE i.provider_type = 'microsoft' AND i.workspace_id IS NULL;

UPDATE public.user_auth_identities i
SET workspace_id = g.workspace_id
FROM graph_identity_home g
WHERE g.id = i.id AND NOT g.sign_in AND g.workspace_id IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM public.user_auth_identities o
                  WHERE o.workspace_id = g.workspace_id AND o.provider_type = 'microsoft'
                    AND o.external_id = i.external_id);

INSERT INTO public.address_migration_review (action, user_uuid, reason, row_data)
SELECT 'graph_identity_unscoped', i.user_uuid,
       'a directory-written Microsoft identity that could not be placed in one workspace; it stays global, and the person is an account by it',
       to_jsonb(i) - 'metadata' - 'password_hash'
FROM public.user_auth_identities i
JOIN graph_identity_home g ON g.id = i.id
WHERE NOT g.sign_in AND i.workspace_id IS NULL
ORDER BY i.id;

-- ============ Kinds ============
ALTER TABLE public.users
    ADD COLUMN home_workspace_id integer
        DEFAULT NULLIF(current_setting('app.workspace_id', true), '')::integer
        CONSTRAINT users_home_workspace_id_fkey REFERENCES public.workspaces (id)
        ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED,
    ADD COLUMN claimed_at timestamptz,
    ADD COLUMN claim_reason text,
    ADD COLUMN absorbed_into uuid
        CONSTRAINT users_absorbed_into_fkey REFERENCES public.users (uuid),
    ADD COLUMN is_shared boolean NOT NULL DEFAULT false;

-- The backfill sets every row explicitly; the default is for new inserts.
CREATE TEMP TABLE person_kinds ON COMMIT DROP AS
SELECT u.uuid,
       u.created_at,
       CASE
           WHEN public.has_global_identity(u.uuid) THEN 'global_identity'
           WHEN public.has_local_password(u.uuid) THEN 'credential'
           WHEN EXISTS (SELECT 1 FROM public.passkey_credentials p WHERE p.user_uuid = u.uuid) THEN 'passkey'
           WHEN u.platform_role <> 'user' THEN 'platform_role'
           WHEN EXISTS (SELECT 1 FROM public.workspace_members m
                        WHERE m.user_uuid = u.uuid AND m.role IN ('owner', 'admin', 'agent')) THEN 'staff_seat'
           WHEN (SELECT count(*) FROM person_workspaces pw WHERE pw.uid = u.uuid) > 1 THEN 'legacy-multi-workspace'
           WHEN (SELECT count(*) FROM person_workspaces pw WHERE pw.uid = u.uuid) = 0 THEN 'legacy-orphan'
       END AS reason,
       (SELECT min(pw.workspace_id) FROM person_workspaces pw WHERE pw.uid = u.uuid) AS only_workspace
FROM public.users u;

UPDATE public.users u
SET claimed_at = CASE WHEN k.reason IS NULL THEN NULL ELSE k.created_at END,
    claim_reason = k.reason,
    home_workspace_id = CASE WHEN k.reason IS NULL THEN k.only_workspace END
FROM person_kinds k
WHERE k.uuid = u.uuid;
-- Check the homes now: the deferred key's queued checks would otherwise
-- refuse the ALTER TABLE below on any database with people.
SET CONSTRAINTS public.users_home_workspace_id_fkey IMMEDIATE;

INSERT INTO public.address_migration_review (action, user_uuid, reason)
SELECT 'orphan', k.uuid,
       'no workspace names this person; kept as an account with no global trust'
FROM person_kinds k WHERE k.reason = 'legacy-orphan';

INSERT INTO public.address_migration_review (action, user_uuid, reason, row_data)
SELECT 'legacy_multi_workspace', k.uuid,
       'a person of several workspaces with no account reason; kept as an account with no global trust until slice 2 splits it into contacts',
       jsonb_build_object('workspaces',
           (SELECT jsonb_agg(pw.workspace_id ORDER BY pw.workspace_id)
            FROM person_workspaces pw WHERE pw.uid = k.uuid))
FROM person_kinds k WHERE k.reason = 'legacy-multi-workspace';

-- A legacy account's own rows are nobody's trusted claim (1a already left
-- every non-account row unverified; this is the guarantee).
UPDATE public.user_emails ue
SET standing = 'unverified'
FROM person_kinds k
WHERE k.uuid = ue.user_uuid AND k.reason IN ('legacy-multi-workspace', 'legacy-orphan')
  AND ue.standing <> 'unverified';

ALTER TABLE public.users
    ADD CONSTRAINT users_kind_check
        CHECK ((claimed_at IS NULL) = (home_workspace_id IS NOT NULL)),
    ADD CONSTRAINT users_claim_reason_set_check
        CHECK ((claimed_at IS NULL) = (claim_reason IS NULL)),
    ADD CONSTRAINT users_shared_is_contact_check
        CHECK (NOT is_shared OR claimed_at IS NULL);
CREATE INDEX idx_users_home_workspace_id ON public.users (home_workspace_id)
    WHERE home_workspace_id IS NOT NULL;

-- ============ What a workspace knows ============
CREATE TABLE public.person_addresses (
    id bigserial PRIMARY KEY,
    workspace_id integer NOT NULL
        DEFAULT NULLIF(current_setting('app.workspace_id', true), '')::integer
        REFERENCES public.workspaces (id) ON DELETE CASCADE,
    holder text NOT NULL CHECK (holder IN ('person', 'workspace')),
    user_uuid uuid,
    email varchar(320) NOT NULL,
    email_key text GENERATED ALWAYS AS (lower(email::text)) STORED NOT NULL,
    kind text NOT NULL CHECK (kind IN ('own', 'typed', 'directory', 'ours')),
    trust text NOT NULL DEFAULT 'none'
        CHECK (trust IN ('none', 'vouched', 'proven_here', 'own_proven')),
    is_mail_address boolean NOT NULL DEFAULT false,
    added_by uuid REFERENCES public.users (uuid) ON DELETE SET NULL,
    -- Where the row came from: a channel, the workspace's sending identity,
    -- a directory, an import. Free text, for the admin's view.
    source text,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT person_addresses_holder_user_check
        CHECK ((holder = 'workspace') = (user_uuid IS NULL)),
    CONSTRAINT person_addresses_ours_check
        CHECK ((kind = 'ours') = (holder = 'workspace')),
    CONSTRAINT person_addresses_mail_is_a_person_check
        CHECK (NOT is_mail_address OR holder = 'person'),
    CONSTRAINT person_addresses_own_proven_check
        CHECK (trust <> 'own_proven' OR kind = 'own'),
    CONSTRAINT person_addresses_workspace_email_key UNIQUE (workspace_id, email_key),
    -- An address belongs to a person of the workspace (`person_of_workspace`,
    -- checked by `person_addresses_person_guard`): its contact, or an account
    -- the workspace names. A seat row is not required: one means membership
    -- and nothing else, and people removed under 1.0 have none.
    CONSTRAINT person_addresses_user_uuid_fkey FOREIGN KEY (user_uuid)
        REFERENCES public.users (uuid) ON DELETE CASCADE
);
CREATE UNIQUE INDEX person_addresses_one_mail_address
    ON public.person_addresses (workspace_id, user_uuid) WHERE is_mail_address;
CREATE INDEX idx_person_addresses_user ON public.person_addresses (user_uuid);
ALTER TABLE public.person_addresses OWNER TO nosdesk_admin;
ALTER SEQUENCE public.person_addresses_id_seq OWNER TO nosdesk_admin;
ALTER TABLE public.person_addresses ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.person_addresses FORCE ROW LEVEL SECURITY;
CREATE POLICY person_addresses_workspace_isolation ON public.person_addresses
    USING (workspace_id = NULLIF(current_setting('app.workspace_id', true), '')::integer)
    WITH CHECK (workspace_id = NULLIF(current_setting('app.workspace_id', true), '')::integer);
GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE public.person_addresses TO nosdesk_app;
GRANT USAGE ON SEQUENCE public.person_addresses_id_seq TO nosdesk_app;
CREATE TRIGGER set_updated_at BEFORE UPDATE ON public.person_addresses
    FOR EACH ROW EXECUTE FUNCTION public.diesel_set_updated_at();

-- An existing account entered a workspace on an address the workspace mapped
-- to a contact: the address moved to the account, the contact's mail reads
-- the account's, and slice 2 absorbs the contact into the account.
CREATE TABLE public.absorb_pending (
    workspace_id integer NOT NULL
        DEFAULT NULLIF(current_setting('app.workspace_id', true), '')::integer
        REFERENCES public.workspaces (id) ON DELETE CASCADE,
    contact_uuid uuid NOT NULL REFERENCES public.users (uuid) ON DELETE CASCADE,
    account_uuid uuid NOT NULL REFERENCES public.users (uuid) ON DELETE CASCADE,
    email_key text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (workspace_id, contact_uuid)
);
CREATE INDEX idx_absorb_pending_account ON public.absorb_pending (account_uuid);
ALTER TABLE public.absorb_pending OWNER TO nosdesk_admin;
ALTER TABLE public.absorb_pending ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.absorb_pending FORCE ROW LEVEL SECURITY;
CREATE POLICY absorb_pending_workspace_isolation ON public.absorb_pending
    USING (workspace_id = NULLIF(current_setting('app.workspace_id', true), '')::integer)
    WITH CHECK (workspace_id = NULLIF(current_setting('app.workspace_id', true), '')::integer);
GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE public.absorb_pending TO nosdesk_app;

-- ============ Who has addresses to copy where ============
-- A contact at home, a legacy multi-workspace person in each workspace that
-- names them, and an account where it holds a seat. No seat row is made up
-- for anyone.
CREATE TEMP TABLE address_people ON COMMIT DROP AS
SELECT DISTINCT pw.workspace_id, pw.uid
FROM person_workspaces pw
JOIN public.users u ON u.uuid = pw.uid
WHERE EXISTS (SELECT 1 FROM public.user_emails ue WHERE ue.user_uuid = pw.uid)
  AND (u.claimed_at IS NULL OR u.claim_reason = 'legacy-multi-workspace'
       OR EXISTS (SELECT 1 FROM public.workspace_members m
                  WHERE m.workspace_id = pw.workspace_id AND m.user_uuid = pw.uid));

-- ============ Backfill: candidates, most deserving first ============
-- Every row a workspace could hold, ranked within (workspace, address):
--   1. our own addresses (a channel's mailbox, the sending identity);
--   2. an account's own trusted primary;
--   3. the rows of contacts and legacy multi-workspace people;
--   4. an account's untrusted primary, so it keeps a mail address;
-- then the oldest person, then the row. The first of each address wins; the
-- rest are logged.
CREATE TEMP TABLE address_candidates (
    rank integer NOT NULL,
    workspace_id integer NOT NULL,
    holder text NOT NULL,
    user_uuid uuid,
    user_created timestamptz,
    email text NOT NULL,
    kind text NOT NULL,
    trust text NOT NULL,
    is_mail boolean NOT NULL,
    source text,
    user_email_id integer,
    created_at timestamptz NOT NULL
) ON COMMIT DROP;

-- 1. Ours. An IMAP channel's mailbox when its login is an address, and the
-- workspace's own sending identity.
INSERT INTO address_candidates
SELECT 1, c.workspace_id, 'workspace', NULL, NULL, btrim(c.config ->> 'username'),
       'ours', 'none', false, 'channel:' || c.id, NULL, c.created_at
FROM public.channels c
WHERE c.provider = 'email_imap'
  AND btrim(coalesce(c.config ->> 'username', '')) ~* '^[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}$';

INSERT INTO address_candidates
SELECT 1, s.workspace_id, 'workspace', NULL, NULL, btrim(s.from_email),
       'ours', 'none', false, 'sending_identity', NULL, s.created_at
FROM public.workspace_email_settings s
WHERE btrim(coalesce(s.from_email, '')) ~* '^[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}$';

-- 2. An account's trusted primary, in each workspace where it holds a seat.
-- A legacy verified row that lost its global trust keeps proven_here, so the
-- workspace's decisions don't change today.
INSERT INTO address_candidates
SELECT 2, m.workspace_id, 'person', u.uuid, u.created_at, ue.email, 'own',
       CASE WHEN ue.standing = 'proven' THEN 'own_proven'
            WHEN ue.is_verified THEN 'proven_here'
            ELSE 'none' END,
       true, ue.source, ue.id, ue.created_at
FROM public.users u
JOIN public.user_emails ue ON ue.user_uuid = u.uuid AND ue.is_primary
JOIN public.workspace_members m ON m.user_uuid = u.uuid
WHERE u.claimed_at IS NOT NULL AND ue.standing IN ('held', 'proven');

-- 3. Contacts' rows at home, and every row of a legacy multi-workspace
-- person in each workspace that names them. A verified row becomes
-- proven_here, or vouched when a directory or a sign-in provider verified it.
INSERT INTO address_candidates
SELECT 3, ap.workspace_id, 'person', u.uuid, u.created_at, ue.email,
       CASE WHEN ue.source IN ('microsoft', 'entra', 'ldap') OR ue.source LIKE 'http%'
            THEN 'directory' ELSE 'typed' END,
       CASE WHEN NOT ue.is_verified THEN 'none'
            WHEN ue.proven_at IS NULL
                 AND (ue.source IN ('microsoft', 'entra', 'ldap') OR ue.source LIKE 'http%')
            THEN 'vouched'
            ELSE 'proven_here' END,
       ue.is_primary, ue.source, ue.id, ue.created_at
FROM address_people ap
JOIN public.users u ON u.uuid = ap.uid
JOIN public.user_emails ue ON ue.user_uuid = u.uuid
WHERE (u.claimed_at IS NULL AND u.home_workspace_id = ap.workspace_id)
   OR u.claim_reason = 'legacy-multi-workspace';

-- 4. An account's untrusted primary (a conflict's loser, a legacy orphan has
-- no workspace), so a seated account keeps a mail address.
INSERT INTO address_candidates
SELECT 4, m.workspace_id, 'person', u.uuid, u.created_at, ue.email, 'own',
       CASE WHEN ue.is_verified THEN 'proven_here' ELSE 'none' END,
       true, ue.source, ue.id, ue.created_at
FROM public.users u
JOIN public.user_emails ue ON ue.user_uuid = u.uuid AND ue.is_primary
JOIN public.workspace_members m ON m.user_uuid = u.uuid
WHERE u.claimed_at IS NOT NULL AND u.claim_reason <> 'legacy-multi-workspace'
  AND ue.standing = 'unverified';

CREATE TEMP TABLE address_ranked ON COMMIT DROP AS
SELECT c.*,
       row_number() OVER (
           PARTITION BY c.workspace_id, lower(c.email)
           ORDER BY c.rank, c.user_created NULLS FIRST, c.user_uuid, c.is_mail DESC,
                    c.user_email_id NULLS FIRST, c.created_at, c.source COLLATE "C", c.email COLLATE "C"
       ) AS rn,
       first_value(c.user_uuid) OVER (
           PARTITION BY c.workspace_id, lower(c.email)
           ORDER BY c.rank, c.user_created NULLS FIRST, c.user_uuid, c.is_mail DESC,
                    c.user_email_id NULLS FIRST, c.created_at, c.source COLLATE "C", c.email COLLATE "C"
       ) AS winner_uuid
FROM address_candidates c;

INSERT INTO public.address_migration_review
    (action, user_uuid, workspace_id, user_email_id, email, email_key, reason, kept_user_uuid, row_data)
SELECT CASE WHEN w.holder = 'workspace' THEN 'ours_took_address' ELSE 'workspace_duplicate' END,
       r.user_uuid, r.workspace_id, r.user_email_id, r.email, lower(r.email),
       CASE WHEN w.holder = 'workspace'
            THEN 'one of the workspace''s own addresses; the person keeps it for sign-in and has no mail address there by it'
            ELSE 'another person of the workspace holds this address there; slice 2 absorbs one into the other' END,
       r.winner_uuid,
       jsonb_build_object('kind', r.kind, 'trust', r.trust, 'mail_address', r.is_mail)
FROM address_ranked r
JOIN address_ranked w ON w.workspace_id = r.workspace_id AND lower(w.email) = lower(r.email) AND w.rn = 1
WHERE r.rn > 1 AND r.user_uuid IS NOT NULL
  AND r.user_uuid IS DISTINCT FROM r.winner_uuid;

-- Deterministic from the rows it reads: the ids in a fixed order, and each
-- record's times its source row's, so a restore that migrates the same rows
-- gets the same records.
ALTER TABLE public.person_addresses DISABLE TRIGGER set_updated_at;
INSERT INTO public.person_addresses
    (workspace_id, holder, user_uuid, email, kind, trust, is_mail_address, source,
     created_at, updated_at)
SELECT r.workspace_id, r.holder, r.user_uuid, r.email, r.kind, r.trust, false, r.source,
       r.created_at, r.created_at
FROM address_ranked r
WHERE r.rn = 1
ORDER BY r.workspace_id, lower(r.email);

-- One mail address per person per workspace: the primary's row when the
-- person kept it, else the oldest row the person holds there.
UPDATE public.person_addresses pa
SET is_mail_address = true
FROM (
    SELECT DISTINCT ON (pa2.workspace_id, pa2.user_uuid) pa2.id
    FROM public.person_addresses pa2
    LEFT JOIN address_ranked r
      ON r.workspace_id = pa2.workspace_id AND lower(r.email) = pa2.email_key AND r.rn = 1
    WHERE pa2.holder = 'person'
    ORDER BY pa2.workspace_id, pa2.user_uuid, coalesce(r.is_mail, false) DESC,
             pa2.created_at, pa2.id
) pick
WHERE pa.id = pick.id;
ALTER TABLE public.person_addresses ENABLE TRIGGER set_updated_at;

-- A contact's addresses now live at home only.
DELETE FROM public.user_emails ue
USING public.users u
WHERE u.uuid = ue.user_uuid AND u.claimed_at IS NULL;

ALTER TABLE public.users ENABLE TRIGGER tr_audit_users;
ALTER TABLE public.users ENABLE TRIGGER set_updated_at;
ALTER TABLE public.workspace_members ENABLE TRIGGER tr_audit_workspace_members;
ALTER TABLE public.user_auth_identities ENABLE TRIGGER set_updated_at;

-- ============ The exact unique goes ============
-- `email_key` carries every rule: one trusted holder deployment-wide, one row
-- per address per account, one party per address per workspace.
ALTER TABLE public.user_emails DROP CONSTRAINT user_emails_email_key;

-- ============ One definition of an account ============
CREATE OR REPLACE FUNCTION public.address_is_account(p_user uuid) RETURNS boolean
    LANGUAGE sql STABLE SECURITY DEFINER
    SET search_path = pg_catalog, public
    AS $$
    SELECT coalesce((SELECT u.claimed_at IS NOT NULL FROM public.users u WHERE u.uuid = p_user), false)
$$;

-- Whether `p_user` has a reason to be an account other than a recorded legacy
-- one: a global identity (a Microsoft sign-in among them; the directory's are
-- scoped), a password, a passkey, a platform role, or a staff seat anywhere,
-- current or removed.
CREATE FUNCTION public.account_has_reason(p_user uuid) RETURNS boolean
    LANGUAGE sql STABLE SECURITY DEFINER
    SET search_path = pg_catalog, public
    AS $$
    SELECT public.has_global_identity(p_user)
        OR public.has_local_password(p_user)
        OR EXISTS (SELECT 1 FROM public.passkey_credentials p WHERE p.user_uuid = p_user)
        OR EXISTS (SELECT 1 FROM public.users u
                   WHERE u.uuid = p_user AND u.platform_role <> 'user')
        OR EXISTS (SELECT 1 FROM public.workspace_members m
                   WHERE m.user_uuid = p_user AND m.role IN ('owner', 'admin', 'agent'))
$$;
ALTER FUNCTION public.account_has_reason(uuid) OWNER TO nosdesk_admin;
REVOKE ALL ON FUNCTION public.account_has_reason(uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION public.account_has_reason(uuid)
    TO nosdesk_app, nosdesk_admin, nosdesk_address_gate;

-- Whether `p_user`, claimed as `p_reason`, has the reason an account needs.
-- One place, so a test database can widen it for its fixtures without
-- touching the rule.
CREATE FUNCTION public.account_reason_ok(p_user uuid, p_reason text) RETURNS boolean
    LANGUAGE sql STABLE SECURITY DEFINER
    SET search_path = pg_catalog, public
    AS $$
    SELECT public.account_has_reason(p_user)
$$;
ALTER FUNCTION public.account_reason_ok(uuid, text) OWNER TO nosdesk_admin;
REVOKE ALL ON FUNCTION public.account_reason_ok(uuid, text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION public.account_reason_ok(uuid, text)
    TO nosdesk_app, nosdesk_admin, nosdesk_address_gate;

-- ============ The kind moves one way ============
CREATE FUNCTION public.users_kind_guard() RETURNS trigger
    LANGUAGE plpgsql
    SET search_path = pg_catalog, public
    AS $$
BEGIN
    -- A legacy reason is the migration's record of people from before kinds;
    -- no later write sets one.
    IF NEW.claim_reason LIKE 'legacy-%'
       AND (TG_OP = 'INSERT' OR NEW.claim_reason IS DISTINCT FROM OLD.claim_reason) THEN
        RAISE EXCEPTION 'a legacy account reason is recorded only by the contacts migration'
            USING ERRCODE = 'check_violation', CONSTRAINT = 'users_claim_reason';
    END IF;

    IF TG_OP = 'INSERT' THEN
        IF NEW.claim_reason IS NOT NULL OR NEW.claimed_at IS NOT NULL THEN
            NEW.claimed_at := coalesce(NEW.claimed_at, now());
            NEW.claim_reason := coalesce(NEW.claim_reason, 'unspecified');
            NEW.home_workspace_id := NULL;
        ELSIF NEW.platform_role IS DISTINCT FROM 'user' THEN
            -- A platform role is an account reason of the row itself.
            NEW.claimed_at := now();
            NEW.claim_reason := 'platform_role';
            NEW.home_workspace_id := NULL;
        ELSIF NEW.home_workspace_id IS NULL THEN
            RAISE EXCEPTION 'a new person is a contact of the workspace the write is pinned to, or an account with a claim'
                USING ERRCODE = 'check_violation', CONSTRAINT = 'users_kind_check';
        END IF;
        IF NEW.is_shared AND NEW.claimed_at IS NOT NULL THEN
            RAISE EXCEPTION 'only a contact can stand for a shared mailbox'
                USING ERRCODE = 'check_violation', CONSTRAINT = 'users_shared_is_contact_check';
        END IF;
        RETURN NEW;
    END IF;

    -- UPDATE
    IF OLD.claimed_at IS NULL THEN
        IF NEW.claim_reason IS NOT NULL OR NEW.claimed_at IS NOT NULL THEN
            -- Promotion in place: the contact becomes an account.
            IF OLD.is_shared OR NEW.is_shared THEN
                RAISE EXCEPTION 'a shared contact stands for a team; it never becomes one person''s account'
                    USING ERRCODE = 'check_violation', CONSTRAINT = 'users_shared_is_contact_check';
            END IF;
            NEW.claimed_at := coalesce(NEW.claimed_at, now());
            NEW.claim_reason := coalesce(NEW.claim_reason, 'unspecified');
            NEW.home_workspace_id := NULL;
        ELSE
            IF NEW.home_workspace_id IS DISTINCT FROM OLD.home_workspace_id THEN
                RAISE EXCEPTION 'a contact never leaves its home workspace'
                    USING ERRCODE = 'check_violation', CONSTRAINT = 'contact_home';
            END IF;
            IF NEW.platform_role IS DISTINCT FROM 'user' THEN
                RAISE EXCEPTION 'a contact holds no platform role'
                    USING ERRCODE = 'check_violation', CONSTRAINT = 'contact_home';
            END IF;
        END IF;
        RETURN NEW;
    END IF;

    -- An account.
    IF NEW.claimed_at IS NULL THEN
        -- Only slice 2's split: a legacy multi-workspace account with no
        -- other reason and seats in one workspace becomes a contact there.
        IF OLD.claim_reason = 'legacy-multi-workspace'
           AND NEW.home_workspace_id IS NOT NULL
           AND NOT public.account_has_reason(OLD.uuid)
           AND NOT EXISTS (SELECT 1 FROM public.workspace_members m
                           WHERE m.user_uuid = OLD.uuid
                             AND m.workspace_id <> NEW.home_workspace_id) THEN
            NEW.claim_reason := NULL;
            RETURN NEW;
        END IF;
        RAISE EXCEPTION 'an account never becomes a contact'
            USING ERRCODE = 'check_violation', CONSTRAINT = 'users_kind_check';
    END IF;
    IF NEW.home_workspace_id IS NOT NULL THEN
        RAISE EXCEPTION 'an account has no home workspace'
            USING ERRCODE = 'check_violation', CONSTRAINT = 'users_kind_check';
    END IF;
    IF NEW.is_shared THEN
        RAISE EXCEPTION 'only a contact can stand for a shared mailbox'
            USING ERRCODE = 'check_violation', CONSTRAINT = 'users_shared_is_contact_check';
    END IF;
    RETURN NEW;
END
$$;
ALTER FUNCTION public.users_kind_guard() OWNER TO nosdesk_admin;
CREATE TRIGGER users_kind_guard
    BEFORE INSERT OR UPDATE ON public.users
    FOR EACH ROW EXECUTE FUNCTION public.users_kind_guard();

-- The reason is checked once, at commit, when an account is first claimed:
-- the write that is its reason (the identity, the password, the seat) may
-- come later in the same transaction.
CREATE FUNCTION public.users_claim_reason_check() RETURNS trigger
    LANGUAGE plpgsql
    SET search_path = pg_catalog, public
    AS $$
DECLARE
    v_claimed timestamptz;
    v_reason text;
BEGIN
    SELECT claimed_at, claim_reason INTO v_claimed, v_reason
    FROM public.users WHERE uuid = NEW.uuid;
    IF v_claimed IS NULL THEN
        RETURN NULL;
    END IF;
    IF TG_OP = 'UPDATE' AND OLD.claimed_at IS NOT NULL THEN
        RETURN NULL;
    END IF;
    IF v_reason IN ('legacy-multi-workspace', 'legacy-orphan')
       OR public.account_reason_ok(NEW.uuid, v_reason) THEN
        RETURN NULL;
    END IF;
    RAISE EXCEPTION 'an account needs a reason: a global identity, a password, a passkey, a staff seat or a platform role (claimed as %)', v_reason
        USING ERRCODE = 'check_violation', CONSTRAINT = 'users_claim_reason';
END
$$;
ALTER FUNCTION public.users_claim_reason_check() OWNER TO nosdesk_admin;
CREATE CONSTRAINT TRIGGER users_claim_reason_check
    AFTER INSERT OR UPDATE OF claimed_at, claim_reason ON public.users
    DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW EXECUTE FUNCTION public.users_claim_reason_check();

-- A shared contact is never absorbed into an account.
CREATE FUNCTION public.absorb_pending_guard() RETURNS trigger
    LANGUAGE plpgsql
    SET search_path = pg_catalog, public
    AS $$
BEGIN
    IF EXISTS (SELECT 1 FROM public.users WHERE uuid = NEW.contact_uuid
               AND (is_shared OR claimed_at IS NOT NULL)) THEN
        RAISE EXCEPTION 'only a contact that stands for one person is absorbed'
            USING ERRCODE = 'check_violation', CONSTRAINT = 'absorb_pending_contact';
    END IF;
    IF NOT EXISTS (SELECT 1 FROM public.users WHERE uuid = NEW.account_uuid
                   AND claimed_at IS NOT NULL) THEN
        RAISE EXCEPTION 'a contact is absorbed only into an account'
            USING ERRCODE = 'check_violation', CONSTRAINT = 'absorb_pending_contact';
    END IF;
    RETURN NEW;
END
$$;
ALTER FUNCTION public.absorb_pending_guard() OWNER TO nosdesk_admin;
CREATE TRIGGER absorb_pending_guard
    BEFORE INSERT OR UPDATE ON public.absorb_pending
    FOR EACH ROW EXECUTE FUNCTION public.absorb_pending_guard();

-- ============ Promotion in place ============
-- A contact becomes the account an account event makes (`p_reason`): the
-- claim is set and the home cleared, the uuid kept; its typed name and
-- avatar become its persona at home when it has none (D1); its mail address
-- there becomes the account's own primary address, unverified until the
-- event's claim (`address_claim`) raises it. Returns that address, or NULL
-- for an account already or a contact with none. SECURITY DEFINER: the
-- persona is a row of the contact's home whatever the connection is pinned
-- to.
CREATE FUNCTION public.address_promote(p_user uuid, p_reason text) RETURNS text
    LANGUAGE plpgsql
    SECURITY DEFINER
    SET search_path = pg_catalog, public
    AS $$
DECLARE
    v_home integer;
    v_claimed timestamptz;
    v_name text;
    v_avatar text;
    v_email text;
    v_pin text := current_setting('app.workspace_id', true);
BEGIN
    IF p_reason IS NULL OR btrim(p_reason) = '' THEN
        RAISE EXCEPTION 'address_promote: a reason is required'
            USING ERRCODE = 'invalid_parameter_value';
    END IF;
    SELECT home_workspace_id, claimed_at, name, avatar_url
    INTO v_home, v_claimed, v_name, v_avatar
    FROM public.users WHERE uuid = p_user FOR UPDATE;
    IF NOT FOUND OR v_claimed IS NOT NULL THEN
        RETURN NULL;
    END IF;
    -- An account event in one workspace promotes only that workspace's
    -- contact. An unpinned caller is the operator's own (the CLI, a restore).
    IF coalesce(v_pin, '') <> '' AND v_pin::integer IS DISTINCT FROM v_home THEN
        RAISE EXCEPTION 'address_promote: a contact is promoted only by an event in its home workspace'
            USING ERRCODE = 'check_violation', CONSTRAINT = 'contact_home';
    END IF;

    -- The writes below are the contact's home's (its persona, its audit
    -- rows), whatever the event's transaction is pinned to.
    PERFORM set_config('app.workspace_id', v_home::text, true);

    INSERT INTO public.user_profiles (workspace_id, user_uuid, display_name, avatar_url)
    VALUES (v_home, p_user, v_name, v_avatar)
    ON CONFLICT (workspace_id, user_uuid) DO UPDATE
        SET display_name = coalesce(public.user_profiles.display_name, EXCLUDED.display_name),
            avatar_url = coalesce(public.user_profiles.avatar_url, EXCLUDED.avatar_url);

    UPDATE public.users SET claim_reason = p_reason, claimed_at = now() WHERE uuid = p_user;

    SELECT email INTO v_email FROM public.person_addresses
    WHERE workspace_id = v_home AND user_uuid = p_user AND is_mail_address;
    IF v_email IS NOT NULL THEN
        INSERT INTO public.user_emails (user_uuid, email, email_type, is_primary, is_verified, source)
        VALUES (p_user, v_email, 'personal', true, false, 'promoted')
        ON CONFLICT DO NOTHING;
    END IF;
    PERFORM set_config('app.workspace_id', coalesce(v_pin, ''), true);
    RETURN v_email;
END
$$;
ALTER FUNCTION public.address_promote(uuid, text) OWNER TO nosdesk_admin;
REVOKE ALL ON FUNCTION public.address_promote(uuid, text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION public.address_promote(uuid, text) TO nosdesk_app, nosdesk_admin;

-- ============ Contacts stay home ============
-- A contact is seated only at home, and only as a requester. A staff seat at
-- home raises it to an account in place first (design 3.8); its address is
-- then claimed by the seat writer, as every staff seat's is.
CREATE FUNCTION public.workspace_members_contact_guard() RETURNS trigger
    LANGUAGE plpgsql
    SET search_path = pg_catalog, public
    AS $$
DECLARE
    v_home integer;
    v_claimed timestamptz;
BEGIN
    SELECT home_workspace_id, claimed_at INTO v_home, v_claimed
    FROM public.users WHERE uuid = NEW.user_uuid;
    IF v_claimed IS NOT NULL OR NOT FOUND THEN
        RETURN NEW;
    END IF;
    IF NEW.workspace_id IS DISTINCT FROM v_home THEN
        RAISE EXCEPTION 'a contact is seated only in its home workspace'
            USING ERRCODE = 'check_violation', CONSTRAINT = 'contact_home';
    END IF;
    IF NEW.role <> 'member' THEN
        PERFORM public.address_promote(NEW.user_uuid, 'staff_seat');
    END IF;
    RETURN NEW;
END
$$;
ALTER FUNCTION public.workspace_members_contact_guard() OWNER TO nosdesk_admin;
CREATE TRIGGER workspace_members_contact_guard
    BEFORE INSERT OR UPDATE OF workspace_id, user_uuid, role ON public.workspace_members
    FOR EACH ROW EXECUTE FUNCTION public.workspace_members_contact_guard();

-- A contact holds no global address, no global or foreign identity, no
-- password and no passkey.
CREATE FUNCTION public.contact_global_guard() RETURNS trigger
    LANGUAGE plpgsql
    SET search_path = pg_catalog, public
    AS $$
DECLARE
    v_home integer;
    v_claimed timestamptz;
BEGIN
    SELECT home_workspace_id, claimed_at INTO v_home, v_claimed
    FROM public.users WHERE uuid = NEW.user_uuid;
    IF NOT FOUND OR v_claimed IS NOT NULL THEN
        RETURN NEW;
    END IF;
    IF TG_TABLE_NAME = 'user_auth_identities' THEN
        IF NEW.workspace_id IS NOT NULL AND NEW.workspace_id = v_home
           AND NEW.password_hash IS NULL THEN
            RETURN NEW;
        END IF;
        RAISE EXCEPTION 'a contact signs in only through its home workspace''s own providers'
            USING ERRCODE = 'check_violation', CONSTRAINT = 'contact_home';
    END IF;
    RAISE EXCEPTION 'a contact holds no % row; its addresses are its workspace''s', TG_TABLE_NAME
        USING ERRCODE = 'check_violation', CONSTRAINT = 'contact_home';
END
$$;
ALTER FUNCTION public.contact_global_guard() OWNER TO nosdesk_admin;
CREATE TRIGGER user_emails_contact_guard
    BEFORE INSERT OR UPDATE OF user_uuid ON public.user_emails
    FOR EACH ROW EXECUTE FUNCTION public.contact_global_guard();
CREATE TRIGGER user_auth_identities_contact_guard
    BEFORE INSERT OR UPDATE OF user_uuid, workspace_id, password_hash ON public.user_auth_identities
    FOR EACH ROW EXECUTE FUNCTION public.contact_global_guard();
CREATE TRIGGER passkey_credentials_contact_guard
    BEFORE INSERT OR UPDATE OF user_uuid ON public.passkey_credentials
    FOR EACH ROW EXECUTE FUNCTION public.contact_global_guard();

-- ============ Sessions: how each was proven, and where it is bound ============
-- `proven_by` is how the sign-in was proven:
--   account          the account's own sign-in: a password, a passkey, a
--                    deployment identity, the control plane, or mailbox proof
--                    of one of the account's own trusted addresses;
--   workspace_vouch  a workspace's vouch or a proof in it: its SSO, Teams,
--                    the widget, a ticket's or an approval's link, a link to
--                    an address only the workspace recorded.
-- A portal session is bound to its workspace (`workspace_id`) either way: the
-- portal middleware refuses it anywhere else. A vouched session is always
-- bound, and reaches nothing account-wide (`handlers::account::AccountSession`).
-- The agent app's sessions from before this migration are the account's own
-- sign-ins. A portal session from before it can't say how it was opened (a
-- workspace's sign-in, the widget, a link) or which workspace it is bound
-- to, so it ends here: the person signs in to the portal again. Every new
-- session states its proof.
ALTER TABLE public.active_sessions
    ADD COLUMN workspace_id integer REFERENCES public.workspaces (id) ON DELETE CASCADE,
    ADD COLUMN proven_by text NOT NULL DEFAULT 'account'
        CONSTRAINT active_sessions_proven_by_check
            CHECK (proven_by IN ('account', 'workspace_vouch')),
    ADD CONSTRAINT active_sessions_vouch_bound_check
        CHECK (proven_by = 'account' OR workspace_id IS NOT NULL);
ALTER TABLE public.active_sessions ALTER COLUMN proven_by DROP DEFAULT;
DELETE FROM public.active_sessions s
WHERE s.scope_ticket_id IS NOT NULL
   OR s.device_name IN ('Help widget', 'Microsoft Teams')
   OR EXISTS (SELECT 1 FROM public.refresh_tokens r
              WHERE r.session_id = s.session_id AND r.audience = 'portal');
CREATE INDEX idx_active_sessions_workspace_id ON public.active_sessions (workspace_id)
    WHERE workspace_id IS NOT NULL;

-- ============ An address belongs to a person of the workspace ============
-- `p_user` is one of `p_workspace`'s people: its contact (home there), or an
-- account the workspace names: a seat row (any status), a workspace-scoped
-- identity there, or any workspace user column of its rows
-- (`address_user_columns`, the set the contact reference guard covers).
CREATE FUNCTION public.person_of_workspace(p_workspace integer, p_user uuid) RETURNS boolean
    LANGUAGE plpgsql STABLE SECURITY DEFINER
    SET search_path = pg_catalog, public
    AS $$
DECLARE
    v_home integer;
    v_claimed timestamptz;
    c record;
    v_array boolean;
    v_found boolean;
BEGIN
    SELECT home_workspace_id, claimed_at INTO v_home, v_claimed
    FROM public.users WHERE uuid = p_user;
    IF NOT FOUND THEN
        RETURN false;
    END IF;
    IF v_claimed IS NULL THEN
        RETURN v_home = p_workspace;
    END IF;
    IF EXISTS (SELECT 1 FROM public.workspace_members
               WHERE workspace_id = p_workspace AND user_uuid = p_user)
       OR EXISTS (SELECT 1 FROM public.user_auth_identities
                  WHERE workspace_id = p_workspace AND user_uuid = p_user) THEN
        RETURN true;
    END IF;
    FOR c IN SELECT table_name, column_name FROM public.address_user_columns() LOOP
        SELECT a.atttypid = 'uuid[]'::regtype INTO v_array FROM pg_attribute a
        WHERE a.attrelid = ('public.' || quote_ident(c.table_name))::regclass
          AND a.attname = c.column_name;
        IF v_array THEN
            EXECUTE format('SELECT EXISTS (SELECT 1 FROM public.%I WHERE workspace_id = $1 AND $2 = ANY (%I))',
                           c.table_name, c.column_name)
                INTO v_found USING p_workspace, p_user;
        ELSE
            EXECUTE format('SELECT EXISTS (SELECT 1 FROM public.%I WHERE workspace_id = $1 AND %I = $2)',
                           c.table_name, c.column_name)
                INTO v_found USING p_workspace, p_user;
        END IF;
        IF v_found THEN
            RETURN true;
        END IF;
    END LOOP;
    RETURN false;
END
$$;
ALTER FUNCTION public.person_of_workspace(integer, uuid) OWNER TO nosdesk_admin;
REVOKE ALL ON FUNCTION public.person_of_workspace(integer, uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION public.person_of_workspace(integer, uuid)
    TO nosdesk_app, nosdesk_admin;

CREATE FUNCTION public.person_addresses_person_guard() RETURNS trigger
    LANGUAGE plpgsql
    SET search_path = pg_catalog, public
    AS $$
BEGIN
    IF NEW.user_uuid IS NOT NULL
       AND NOT public.person_of_workspace(NEW.workspace_id, NEW.user_uuid) THEN
        RAISE EXCEPTION 'an address belongs to a person of its workspace'
            USING ERRCODE = 'check_violation', CONSTRAINT = 'contact_home';
    END IF;
    RETURN NEW;
END
$$;
ALTER FUNCTION public.person_addresses_person_guard() OWNER TO nosdesk_admin;
CREATE TRIGGER person_addresses_person_guard
    BEFORE INSERT OR UPDATE OF workspace_id, user_uuid ON public.person_addresses
    FOR EACH ROW EXECUTE FUNCTION public.person_addresses_person_guard();

-- ============ References to a contact stay home ============
-- Every user column of a workspace table names, for a contact, only a row of
-- that contact's home. `person_addresses` carries a composite key to
-- `workspace_members`; every other user column gets this trigger, installed
-- from the catalog by `address_install_contact_guards` (each migration that
-- adds such a column runs it again; a CI test checks the coverage).
CREATE FUNCTION public.contact_reference_guard() RETURNS trigger
    LANGUAGE plpgsql
    SET search_path = pg_catalog, public
    AS $$
DECLARE
    v_ws integer;
    v_col text;
    v_val text;
    v_bad uuid;
BEGIN
    -- Each named column is read on its own, never the whole row, so a row
    -- with a large column (a document snapshot) costs nothing extra.
    EXECUTE 'SELECT ($1).workspace_id' INTO v_ws USING NEW;
    IF v_ws IS NULL THEN
        RETURN NEW;
    END IF;
    FOREACH v_col IN ARRAY TG_ARGV LOOP
        EXECUTE format('SELECT ($1).%I::text', v_col) INTO v_val USING NEW;
        IF v_val IS NULL THEN
            CONTINUE;
        END IF;
        IF left(v_val, 1) = '{' THEN
            SELECT u.uuid INTO v_bad
            FROM unnest(v_val::uuid[]) AS e(x)
            JOIN public.users u ON u.uuid = e.x
            WHERE u.home_workspace_id IS NOT NULL AND u.home_workspace_id <> v_ws
            LIMIT 1;
        ELSE
            SELECT u.uuid INTO v_bad FROM public.users u
            WHERE u.uuid = v_val::uuid AND u.home_workspace_id IS NOT NULL
              AND u.home_workspace_id <> v_ws;
        END IF;
        IF v_bad IS NOT NULL THEN
            RAISE EXCEPTION '%.% names a contact of another workspace', TG_TABLE_NAME, v_col
                USING ERRCODE = 'check_violation', CONSTRAINT = 'contact_home';
        END IF;
    END LOOP;
    RETURN NEW;
END
$$;
ALTER FUNCTION public.contact_reference_guard() OWNER TO nosdesk_admin;

CREATE FUNCTION public.address_install_contact_guards() RETURNS void
    LANGUAGE plpgsql
    SET search_path = pg_catalog, public
    AS $$
DECLARE
    t record;
BEGIN
    FOR t IN
        SELECT table_name, array_agg(column_name ORDER BY column_name) AS cols
        FROM public.address_user_columns()
        GROUP BY table_name
    LOOP
        EXECUTE format('DROP TRIGGER IF EXISTS contact_reference_guard ON public.%I', t.table_name);
        EXECUTE format(
            'CREATE TRIGGER contact_reference_guard BEFORE INSERT OR UPDATE OF %s ON public.%I '
            'FOR EACH ROW EXECUTE FUNCTION public.contact_reference_guard(%s)',
            (SELECT string_agg(quote_ident(c), ', ') FROM unnest(t.cols || ARRAY['workspace_id']) AS c),
            t.table_name,
            (SELECT string_agg(quote_literal(c), ', ') FROM unnest(t.cols) AS c));
    END LOOP;
END
$$;
SELECT public.address_install_contact_guards();

-- ============ An account's own address in each workspace ============
-- Mirror `p_user`'s primary address into `p_workspace`, where it holds a seat
-- row, as its mail address there (`kind = 'own'`; `own_proven` when proven).
-- An untrusted primary takes the row only where nobody else holds it. A
-- trusted one is its owner's:
-- a contact holding it in the workspace hands it over (the interim move,
-- recorded in `absorb_pending`), and so does another account's typed or
-- directory row; one of the workspace's own addresses is never taken, and
-- the account has no mail address there by it. Every change is logged.
-- SECURITY DEFINER as the BYPASSRLS owner: an address write in one workspace
-- reaches the account's rows in all of them.
CREATE FUNCTION public.person_addresses_sync_own(p_user uuid, p_workspace integer) RETURNS void
    LANGUAGE plpgsql
    SECURITY DEFINER
    SET search_path = pg_catalog, public
    AS $$
DECLARE
    v_claimed timestamptz;
    v_email text;
    v_key text;
    v_standing text;
    v_trusted boolean;
    r record;
    v_holder_contact boolean;
    v_holder_shared boolean;
BEGIN
    SELECT claimed_at INTO v_claimed FROM public.users WHERE uuid = p_user;
    IF NOT FOUND OR v_claimed IS NULL THEN
        RETURN;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM public.workspace_members
                   WHERE workspace_id = p_workspace AND user_uuid = p_user) THEN
        RETURN;
    END IF;

    SELECT email, email_key, standing INTO v_email, v_key, v_standing
    FROM public.user_emails WHERE user_uuid = p_user AND is_primary;
    v_trusted := v_standing IN ('held', 'proven');

    -- An own row mirrors the primary and nothing else.
    DELETE FROM public.person_addresses
    WHERE workspace_id = p_workspace AND user_uuid = p_user AND kind = 'own'
      AND (v_key IS NULL OR email_key <> v_key);

    IF v_key IS NOT NULL THEN
        SELECT * INTO r FROM public.person_addresses
        WHERE workspace_id = p_workspace AND email_key = v_key FOR UPDATE;
        IF NOT FOUND THEN
            INSERT INTO public.person_addresses
                (workspace_id, holder, user_uuid, email, kind, trust, source)
            VALUES (p_workspace, 'person', p_user, v_email, 'own',
                    CASE WHEN v_standing = 'proven' THEN 'own_proven' ELSE 'none' END,
                    'account');
        ELSIF r.holder = 'workspace' THEN
            NULL;
        ELSIF r.user_uuid = p_user THEN
            UPDATE public.person_addresses
            SET kind = 'own', email = v_email,
                trust = CASE WHEN v_standing = 'proven' THEN 'own_proven'
                             WHEN r.trust = 'own_proven' THEN 'proven_here'
                             ELSE r.trust END
            WHERE id = r.id;
        ELSIF v_trusted THEN
            SELECT claimed_at IS NULL, is_shared INTO v_holder_contact, v_holder_shared
            FROM public.users WHERE uuid = r.user_uuid;
            IF v_holder_shared THEN
                INSERT INTO public.address_migration_review
                    (action, user_uuid, workspace_id, email, email_key, kept_user_uuid, reason)
                VALUES ('address_kept_by_shared_contact', p_user, p_workspace, v_email, v_key,
                        r.user_uuid,
                        'a shared contact of the workspace holds the account''s address there; the account has no mail address there by it');
            ELSE
                UPDATE public.person_addresses
                SET user_uuid = p_user, kind = 'own', email = v_email, is_mail_address = false,
                    trust = CASE WHEN v_standing = 'proven' THEN 'own_proven' ELSE r.trust END,
                    added_by = NULL, source = 'account'
                WHERE id = r.id;
                IF v_holder_contact THEN
                    INSERT INTO public.absorb_pending (workspace_id, contact_uuid, account_uuid, email_key)
                    VALUES (p_workspace, r.user_uuid, p_user, v_key)
                    ON CONFLICT (workspace_id, contact_uuid) DO NOTHING;
                END IF;
                INSERT INTO public.address_migration_review
                    (action, user_uuid, workspace_id, email, email_key, kept_user_uuid, reason)
                VALUES ('address_moved', r.user_uuid, p_workspace, v_email, v_key, p_user,
                        CASE WHEN v_holder_contact
                             THEN 'the account that holds this address entered the workspace; the contact''s mail reads the account''s until slice 2 absorbs it'
                             ELSE 'the account that holds this address entered the workspace; another account''s typed row for it moved to its owner' END);
            END IF;
        END IF;

        IF EXISTS (SELECT 1 FROM public.person_addresses
                   WHERE workspace_id = p_workspace AND email_key = v_key AND user_uuid = p_user) THEN
            UPDATE public.person_addresses SET is_mail_address = false
            WHERE workspace_id = p_workspace AND user_uuid = p_user AND is_mail_address
              AND email_key <> v_key;
            UPDATE public.person_addresses SET is_mail_address = true
            WHERE workspace_id = p_workspace AND user_uuid = p_user AND email_key = v_key
              AND NOT is_mail_address;
        END IF;
    END IF;

    IF NOT EXISTS (SELECT 1 FROM public.person_addresses
                   WHERE workspace_id = p_workspace AND user_uuid = p_user AND is_mail_address) THEN
        UPDATE public.person_addresses SET is_mail_address = true
        WHERE id = (SELECT id FROM public.person_addresses
                    WHERE workspace_id = p_workspace AND user_uuid = p_user
                    ORDER BY created_at, id LIMIT 1);
    END IF;
END
$$;
ALTER FUNCTION public.person_addresses_sync_own(uuid, integer) OWNER TO nosdesk_admin;
REVOKE ALL ON FUNCTION public.person_addresses_sync_own(uuid, integer) FROM PUBLIC;

CREATE FUNCTION public.person_addresses_sync_own_all(p_user uuid) RETURNS void
    LANGUAGE plpgsql
    SECURITY DEFINER
    SET search_path = pg_catalog, public
    AS $$
DECLARE
    w integer;
BEGIN
    FOR w IN SELECT workspace_id FROM public.workspace_members WHERE user_uuid = p_user
             ORDER BY workspace_id LOOP
        PERFORM public.person_addresses_sync_own(p_user, w);
    END LOOP;
END
$$;
ALTER FUNCTION public.person_addresses_sync_own_all(uuid) OWNER TO nosdesk_admin;
REVOKE ALL ON FUNCTION public.person_addresses_sync_own_all(uuid) FROM PUBLIC;

CREATE FUNCTION public.person_addresses_own_trigger() RETURNS trigger
    LANGUAGE plpgsql
    SECURITY DEFINER
    SET search_path = pg_catalog, public
    AS $$
BEGIN
    IF TG_TABLE_NAME = 'workspace_members' THEN
        PERFORM public.person_addresses_sync_own(NEW.user_uuid, NEW.workspace_id);
    ELSIF TG_TABLE_NAME = 'users' THEN
        PERFORM public.person_addresses_sync_own_all(NEW.uuid);
    ELSE
        IF TG_OP <> 'INSERT' THEN
            PERFORM public.person_addresses_sync_own_all(OLD.user_uuid);
        END IF;
        IF TG_OP <> 'DELETE' AND (TG_OP = 'INSERT' OR NEW.user_uuid <> OLD.user_uuid) THEN
            PERFORM public.person_addresses_sync_own_all(NEW.user_uuid);
        END IF;
    END IF;
    RETURN NULL;
END
$$;
ALTER FUNCTION public.person_addresses_own_trigger() OWNER TO nosdesk_admin;

CREATE TRIGGER person_addresses_own_from_user_emails
    AFTER INSERT OR UPDATE OF email, is_primary, standing, user_uuid OR DELETE ON public.user_emails
    FOR EACH ROW EXECUTE FUNCTION public.person_addresses_own_trigger();
CREATE TRIGGER person_addresses_own_from_seat
    AFTER INSERT ON public.workspace_members
    FOR EACH ROW EXECUTE FUNCTION public.person_addresses_own_trigger();
CREATE TRIGGER person_addresses_own_from_claim
    AFTER UPDATE OF claimed_at, claim_reason ON public.users
    FOR EACH ROW WHEN (OLD.claimed_at IS NULL AND NEW.claimed_at IS NOT NULL)
    EXECUTE FUNCTION public.person_addresses_own_trigger();
