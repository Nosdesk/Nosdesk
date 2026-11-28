-- Global standing of an account's own addresses, and the one gate that raises it.
--
-- `standing` says what an address means for the whole deployment:
--   unverified  the person added it, or something vouched for it inside one
--               workspace (its SSO, a directory, a portal proof);
--   held        an account's sign-in identifier, not proven by its mailbox;
--   proven      proven by the account's mailbox, or asserted by the control
--               plane.
-- At most one account holds an address as held or proven, compared
-- case-insensitively (`email_key`). The exact UNIQUE(email) stays.
--
-- Only `address_claim`, owned by the NOLOGIN role `nosdesk_address_gate`,
-- raises standing. A trigger refuses every other write that puts a row into
-- held or proven, whatever the role: the app role, `nosdesk_admin` (which the
-- app switches to) and a superuser connection (the self-hosted default) alike.
-- Only `session_replication_role = replica`, which an instance restore sets to
-- put rows back as they were saved, skips it.
--
-- The backfill never fails on data and deletes nothing it hasn't first copied
-- into `address_migration_review`, which records every demotion and every
-- collapsed case variant. `user_emails` has no audit trigger, so no workspace
-- pin is needed here.

-- ============ The gate role ============
-- Roles are cluster-wide, so this is idempotent like the roles the initial
-- schema creates; the migrator is a superuser on every deployment.
DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'nosdesk_address_gate') THEN
        CREATE ROLE nosdesk_address_gate NOLOGIN NOINHERIT NOBYPASSRLS;
    END IF;
END
$$;

-- ============ Columns ============
ALTER TABLE public.user_emails
    ADD COLUMN standing text NOT NULL DEFAULT 'unverified'
        CONSTRAINT user_emails_standing_check
        CHECK (standing IN ('unverified', 'held', 'proven')),
    ADD COLUMN email_key text GENERATED ALWAYS AS (lower(email::text)) STORED NOT NULL;

-- ============ Review log ============
-- What the backfill changed that someone may want to look at: a row demoted
-- because its holder is deleted or lost a conflict, and a same-account case
-- variant folded into its twin (copied in full before it was removed).
CREATE TABLE IF NOT EXISTS public.address_migration_review (
    id bigserial PRIMARY KEY,
    action text NOT NULL
        CONSTRAINT address_migration_review_action_check
        CHECK (action IN ('collapsed', 'demoted_deleted', 'demoted_conflict')),
    user_uuid uuid NOT NULL REFERENCES public.users (uuid) ON DELETE CASCADE,
    user_email_id integer NOT NULL,
    email text NOT NULL,
    email_key text NOT NULL,
    standing_before text NOT NULL,
    -- NULL for a collapsed row, which no longer exists.
    standing_after text,
    -- The row that kept the address: the twin a case variant folded into, or
    -- the holder that won a conflict.
    kept_user_uuid uuid REFERENCES public.users (uuid) ON DELETE SET NULL,
    kept_email_id integer,
    reason text NOT NULL,
    row_data jsonb NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);
ALTER TABLE public.address_migration_review OWNER TO nosdesk_admin;
ALTER SEQUENCE public.address_migration_review_id_seq OWNER TO nosdesk_admin;
CREATE INDEX IF NOT EXISTS idx_address_migration_review_user ON public.address_migration_review (user_uuid);
GRANT SELECT ON TABLE public.address_migration_review TO nosdesk_app;

-- What `address_claim` refused or settled at run time: another account's
-- claim refused (address in use, or a proof it couldn't accept), a held
-- holder the control plane outranked, a deleted holder demoted.
CREATE TABLE public.address_claim_log (
    id bigserial PRIMARY KEY,
    email_key text NOT NULL,
    -- NULL for an account a projection couldn't create because of it.
    claimant_uuid uuid REFERENCES public.users (uuid) ON DELETE CASCADE,
    holder_uuid uuid REFERENCES public.users (uuid) ON DELETE CASCADE,
    how text NOT NULL,
    outcome text NOT NULL,
    detail text,
    created_at timestamptz NOT NULL DEFAULT now()
);
ALTER TABLE public.address_claim_log OWNER TO nosdesk_admin;
ALTER SEQUENCE public.address_claim_log_id_seq OWNER TO nosdesk_admin;
CREATE INDEX idx_address_claim_log_claimant ON public.address_claim_log (claimant_uuid);
CREATE INDEX idx_address_claim_log_holder ON public.address_claim_log (holder_uuid);
-- The app logs a claim it couldn't make at all (the exact text is another
-- account's row); address_claim logs the rest as the gate role.
GRANT SELECT, INSERT ON TABLE public.address_claim_log TO nosdesk_app;
GRANT USAGE ON SEQUENCE public.address_claim_log_id_seq TO nosdesk_app;

-- ============ Backfill ============
-- Keep each row's updated_at: standing is new, not an edit of the row.
ALTER TABLE public.user_emails DISABLE TRIGGER set_updated_at;

-- Who is an account, from today's tables: a global identity (leaving out a
-- Graph-written global `microsoft` one: directory sync writes those), a local
-- password, a passkey, a platform role, or a staff seat in any workspace,
-- current or removed. One definition, which the backfill and address_claim
-- both read. SECURITY DEFINER as the BYPASSRLS owner: a claim must see the
-- person's seats in every workspace, not the one the connection is pinned to.
CREATE FUNCTION public.address_is_account(p_user uuid) RETURNS boolean
    LANGUAGE sql STABLE SECURITY DEFINER
    SET search_path = pg_catalog, public
    AS $$
    SELECT EXISTS (SELECT 1 FROM public.user_auth_identities i
                   WHERE i.user_uuid = p_user AND i.workspace_id IS NULL
                     AND i.provider_type NOT IN ('local', 'microsoft'))
        OR EXISTS (SELECT 1 FROM public.user_auth_identities i
                   WHERE i.user_uuid = p_user AND i.workspace_id IS NULL
                     AND i.provider_type = 'local' AND i.password_hash IS NOT NULL)
        OR EXISTS (SELECT 1 FROM public.passkey_credentials p WHERE p.user_uuid = p_user)
        OR EXISTS (SELECT 1 FROM public.users u
                   WHERE u.uuid = p_user AND u.platform_role <> 'user')
        OR EXISTS (SELECT 1 FROM public.workspace_members m
                   WHERE m.user_uuid = p_user AND m.role IN ('owner', 'admin', 'agent'))
$$;
ALTER FUNCTION public.address_is_account(uuid) OWNER TO nosdesk_admin;
REVOKE ALL ON FUNCTION public.address_is_account(uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION public.address_is_account(uuid)
    TO nosdesk_app, nosdesk_admin, nosdesk_address_gate;

CREATE TEMP TABLE address_accounts ON COMMIT DROP AS
SELECT u.uuid,
       u.created_at,
       u.deleted_at IS NOT NULL AS deleted,
       public.address_is_account(u.uuid) AS account,
       -- A password or a passkey: the conflict ranking's first key, and what
       -- keeps an account's primary its sign-in identifier.
       (   EXISTS (SELECT 1 FROM public.user_auth_identities i
                   WHERE i.user_uuid = u.uuid AND i.workspace_id IS NULL
                     AND i.provider_type = 'local' AND i.password_hash IS NOT NULL)
        OR EXISTS (SELECT 1 FROM public.passkey_credentials p WHERE p.user_uuid = u.uuid))
           AS credentialed,
       -- Signs in by a global identity other than a password: an OIDC issuer,
       -- the control plane, Microsoft.
       EXISTS (SELECT 1 FROM public.user_auth_identities i
               WHERE i.user_uuid = u.uuid AND i.workspace_id IS NULL
                 AND i.provider_type <> 'local') AS global_sign_in,
       EXISTS (SELECT 1 FROM public.user_auth_identities i
               WHERE i.user_uuid = u.uuid AND i.workspace_id IS NOT NULL) AS scoped_sign_in
FROM public.users u;

-- The partition, first match wins. Only an account's rows can be trusted.
--   proven      a proof on record, a control-plane address, or the issuer the
--               account itself signs in with globally (the control plane's
--               platform issuer, which projection writes as the source);
--   held        the primary of an account with a password or a passkey: its
--               sign-in identifier, whatever wrote it;
--   held        the primary of an account whose only sign-in is a
--               workspace-scoped identity, verified or not; its other rows
--               are unverified (a workspace's SSO or directory vouched for
--               them, which is no global trust);
--   unverified  rows Entra or an issuer wrote;
--   held        the account's primary otherwise, and its other verified rows;
--   unverified  the rest.
CREATE TEMP TABLE address_backfill ON COMMIT DROP AS
SELECT ue.id,
       CASE
           WHEN NOT a.account THEN 'unverified'
           WHEN ue.proven_at IS NOT NULL OR ue.source = 'control-plane' THEN 'proven'
           WHEN ue.source LIKE 'http%' AND EXISTS (
                    SELECT 1 FROM public.user_auth_identities i
                    WHERE i.user_uuid = ue.user_uuid AND i.workspace_id IS NULL
                      AND i.provider_type = ue.source) THEN 'proven'
           WHEN ue.is_primary AND a.credentialed THEN 'held'
           WHEN a.scoped_sign_in AND NOT a.credentialed AND NOT a.global_sign_in THEN
               CASE WHEN ue.is_primary THEN 'held' ELSE 'unverified' END
           WHEN ue.source IN ('microsoft', 'entra') OR ue.source LIKE 'http%' THEN 'unverified'
           WHEN ue.is_primary OR ue.is_verified THEN 'held'
           ELSE 'unverified'
       END AS standing
FROM public.user_emails ue
JOIN address_accounts a ON a.uuid = ue.user_uuid;

UPDATE public.user_emails ue
SET standing = b.standing
FROM address_backfill b
WHERE b.id = ue.id AND b.standing <> 'unverified';

-- A soft-deleted account holds nothing.
INSERT INTO public.address_migration_review
    (action, user_uuid, user_email_id, email, email_key, standing_before, standing_after,
     reason, row_data)
SELECT 'demoted_deleted', ue.user_uuid, ue.id, ue.email, ue.email_key, ue.standing, 'unverified',
       'the account is deleted', to_jsonb(ue)
FROM public.user_emails ue
JOIN address_accounts a ON a.uuid = ue.user_uuid
WHERE a.deleted AND ue.standing <> 'unverified';

UPDATE public.user_emails ue
SET standing = 'unverified'
FROM address_accounts a
WHERE a.uuid = ue.user_uuid AND a.deleted AND ue.standing <> 'unverified';

-- Case variants of one address on one account fold into one row: the primary,
-- else the most trusted, else the newest proof, else the oldest row. The kept
-- row takes the strongest standing, verification and proof of the group, and
-- each other row is copied whole into the review log before it is removed.
CREATE TEMP TABLE address_collapse ON COMMIT DROP AS
SELECT id,
       first_value(id) OVER w AS keep_id,
       row_number() OVER w AS rn,
       count(*) OVER (PARTITION BY user_uuid, email_key) AS n
FROM public.user_emails
WINDOW w AS (
    PARTITION BY user_uuid, email_key
    ORDER BY is_primary DESC,
             CASE standing WHEN 'proven' THEN 2 WHEN 'held' THEN 1 ELSE 0 END DESC,
             proven_at DESC NULLS LAST,
             id ASC
);
DELETE FROM address_collapse WHERE n < 2;

INSERT INTO public.address_migration_review
    (action, user_uuid, user_email_id, email, email_key, standing_before, standing_after,
     kept_user_uuid, kept_email_id, reason, row_data)
SELECT 'collapsed', ue.user_uuid, ue.id, ue.email, ue.email_key, ue.standing, NULL,
       ue.user_uuid, c.keep_id, 'a case variant of another address on the same account',
       to_jsonb(ue)
FROM public.user_emails ue
JOIN address_collapse c ON c.id = ue.id
WHERE c.rn > 1;

UPDATE public.user_emails k
SET standing = CASE g.best WHEN 2 THEN 'proven' WHEN 1 THEN 'held' ELSE 'unverified' END,
    is_verified = k.is_verified OR g.any_verified,
    proven_at = CASE
        WHEN k.proven_at IS NULL THEN g.last_proof
        WHEN g.last_proof IS NULL THEN k.proven_at
        ELSE greatest(k.proven_at, g.last_proof)
    END
FROM (
    SELECT c.keep_id,
           max(CASE ue.standing WHEN 'proven' THEN 2 WHEN 'held' THEN 1 ELSE 0 END) AS best,
           bool_or(ue.is_verified) AS any_verified,
           max(ue.proven_at) AS last_proof
    FROM address_collapse c
    JOIN public.user_emails ue ON ue.id = c.id
    GROUP BY c.keep_id
) g
WHERE k.id = g.keep_id;

DELETE FROM public.user_emails ue
USING address_collapse c
WHERE c.id = ue.id AND c.rn > 1;

-- Two accounts trusted with one address: the one holding it as its primary
-- keeps it, then the one with a password or passkey, then the newest proof,
-- then the oldest account, then the lowest row id, so the order is total.
-- Every other holder is demoted and logged.
CREATE TEMP TABLE address_conflicts ON COMMIT DROP AS
SELECT ue.id,
       row_number() OVER w AS rn,
       first_value(ue.id) OVER w AS winner_id,
       first_value(ue.user_uuid) OVER w AS winner_uuid
FROM public.user_emails ue
JOIN address_accounts a ON a.uuid = ue.user_uuid
WHERE ue.standing IN ('held', 'proven')
WINDOW w AS (
    PARTITION BY ue.email_key
    ORDER BY ue.is_primary DESC, a.credentialed DESC, ue.proven_at DESC NULLS LAST,
             a.created_at ASC, ue.id ASC
);
DELETE FROM address_conflicts WHERE rn < 2;

INSERT INTO public.address_migration_review
    (action, user_uuid, user_email_id, email, email_key, standing_before, standing_after,
     kept_user_uuid, kept_email_id, reason, row_data)
SELECT 'demoted_conflict', ue.user_uuid, ue.id, ue.email, ue.email_key, ue.standing,
       'unverified', c.winner_uuid, c.winner_id,
       'another account holds this address: its primary holder wins, then one with a password or passkey, then the newest proof, then the oldest account',
       to_jsonb(ue)
FROM public.user_emails ue
JOIN address_conflicts c ON c.id = ue.id;

UPDATE public.user_emails ue
SET standing = 'unverified'
FROM address_conflicts c
WHERE c.id = ue.id;

ALTER TABLE public.user_emails ENABLE TRIGGER set_updated_at;

-- ============ Constraints ============
CREATE UNIQUE INDEX user_emails_trusted_email_key
    ON public.user_emails (email_key)
    WHERE standing IN ('held', 'proven');
ALTER TABLE public.user_emails
    ADD CONSTRAINT user_emails_email_key_user_uuid_key UNIQUE (email_key, user_uuid);

-- ============ The gate ============
-- Plain (not SECURITY DEFINER), so `current_user` is whoever wrote the row:
-- the gate role only inside `address_claim`.
CREATE FUNCTION public.user_emails_standing_gate() RETURNS trigger
    LANGUAGE plpgsql
    AS $$
BEGIN
    IF NEW.standing IN ('held', 'proven') AND current_user <> 'nosdesk_address_gate' THEN
        IF TG_OP = 'INSERT'
           OR NEW.standing IS DISTINCT FROM OLD.standing
           OR lower(NEW.email::text) IS DISTINCT FROM lower(OLD.email::text)
           OR NEW.user_uuid IS DISTINCT FROM OLD.user_uuid THEN
            RAISE EXCEPTION 'user_emails standing is raised only through address_claim'
                USING ERRCODE = 'insufficient_privilege',
                      HINT = 'call repository::addresses for an account event';
        END IF;
    END IF;
    RETURN NEW;
END
$$;
ALTER FUNCTION public.user_emails_standing_gate() OWNER TO nosdesk_admin;

CREATE TRIGGER user_emails_standing_gate
    BEFORE INSERT OR UPDATE ON public.user_emails
    FOR EACH ROW EXECUTE FUNCTION public.user_emails_standing_gate();

-- The address lock: one key per address, in a namespace of its own (the
-- two-key form never meets a single-key advisory lock). A transaction that
-- claims several addresses takes them all first, in one sorted pass.
CREATE FUNCTION public.address_lock(p_emails text[]) RETURNS void
    LANGUAGE plpgsql
    SET search_path = pg_catalog, public
    AS $$
DECLARE
    k integer;
BEGIN
    FOR k IN
        SELECT DISTINCT hashtext(lower(btrim(e)))
        FROM unnest(p_emails) AS e
        WHERE btrim(e) <> ''
        ORDER BY 1
    LOOP
        PERFORM pg_advisory_xact_lock(hashtext('nosdesk:address'), k);
    END LOOP;
END
$$;
ALTER FUNCTION public.address_lock(text[]) OWNER TO nosdesk_admin;

-- An account event's claim on one of the account's own addresses, under the
-- address lock. `p_how`:
--   credential     a password or passkey set (staff-set or the person's own);
--   staff_seat     a staff seat granted;
--   mailbox        a link or code the mailbox answered (reset, invitation,
--                  address verification);
--   oidc           a deployment-level OIDC login whose provider verified it;
--   control_plane  the control plane asserts it.
-- The last three prove the mailbox and make the row `proven`; the first two
-- make it `held`. Only an account can hold an address (address_is_account):
-- the event's own write (the password, the seat, the identity) comes first,
-- and a person with no account reason gets 'not_account' and nothing is
-- written. Then, by the address's trusted holder H:
--   none                      the account takes it: 'claimed'
--   the account itself        held becomes proven on a proof: 'raised',
--                             else 'unchanged'
--   another, control plane    a held H is demoted: 'outranked'; a proven H
--                             is a conflict: 'conflict'
--   another, otherwise        'in_use' (credential, staff seat) or
--                             'not_verified' (a proof)
-- A deleted H is demoted first. 'no_row' when the account has no row for the
-- address; 'claimant_deleted' for a deleted account. Every claim that moves
-- standing or is refused is logged with its event (`how`), which is the
-- account reason slice 1b records. It never inserts or removes a row, and it
-- reports refusals as values so the log row commits with the caller.
CREATE FUNCTION public.address_claim(p_user uuid, p_email text, p_how text) RETURNS text
    LANGUAGE plpgsql
    SECURITY DEFINER
    SET search_path = pg_catalog, public
    AS $$
DECLARE
    v_key text := lower(btrim(coalesce(p_email, '')));
    v_target text;
    v_mine_id integer;
    v_mine_standing text;
    v_holder_id integer;
    v_holder_uuid uuid;
    v_holder_standing text;
    v_holder_deleted boolean;
BEGIN
    IF p_how IS NULL
       OR p_how NOT IN ('credential', 'staff_seat', 'mailbox', 'oidc', 'control_plane') THEN
        RAISE EXCEPTION 'address_claim: unknown event %', coalesce(p_how, 'NULL')
            USING ERRCODE = 'invalid_parameter_value';
    END IF;
    IF p_user IS NULL OR v_key = '' THEN
        RETURN 'no_row';
    END IF;
    v_target := CASE WHEN p_how IN ('mailbox', 'oidc', 'control_plane') THEN 'proven' ELSE 'held' END;

    PERFORM pg_advisory_xact_lock(hashtext('nosdesk:address'), hashtext(v_key));

    IF EXISTS (SELECT 1 FROM public.users WHERE uuid = p_user AND deleted_at IS NOT NULL) THEN
        RETURN 'claimant_deleted';
    END IF;
    IF NOT public.address_is_account(p_user) THEN
        RETURN 'not_account';
    END IF;

    SELECT id, standing INTO v_mine_id, v_mine_standing
    FROM public.user_emails
    WHERE user_uuid = p_user AND email_key = v_key
    FOR UPDATE;
    IF NOT FOUND THEN
        RETURN 'no_row';
    END IF;

    SELECT ue.id, ue.user_uuid, ue.standing, u.deleted_at IS NOT NULL
    INTO v_holder_id, v_holder_uuid, v_holder_standing, v_holder_deleted
    FROM public.user_emails ue
    JOIN public.users u ON u.uuid = ue.user_uuid
    WHERE ue.email_key = v_key AND ue.standing IN ('held', 'proven')
    FOR UPDATE OF ue;

    IF v_holder_id IS NOT NULL AND v_holder_uuid <> p_user AND v_holder_deleted THEN
        UPDATE public.user_emails SET standing = 'unverified' WHERE id = v_holder_id;
        INSERT INTO public.address_claim_log (email_key, claimant_uuid, holder_uuid, how, outcome, detail)
        VALUES (v_key, p_user, v_holder_uuid, p_how, 'demoted_deleted_holder',
                'the holder is deleted; its claim on the address was dropped');
        v_holder_id := NULL;
    END IF;

    IF v_holder_id IS NULL THEN
        UPDATE public.user_emails SET standing = v_target WHERE id = v_mine_id;
        INSERT INTO public.address_claim_log (email_key, claimant_uuid, holder_uuid, how, outcome, detail)
        VALUES (v_key, p_user, p_user, p_how, 'claimed', v_target);
        RETURN 'claimed';
    END IF;

    IF v_holder_uuid = p_user THEN
        IF v_target = 'proven' AND v_mine_standing = 'held' THEN
            UPDATE public.user_emails SET standing = 'proven' WHERE id = v_mine_id;
            INSERT INTO public.address_claim_log (email_key, claimant_uuid, holder_uuid, how, outcome, detail)
            VALUES (v_key, p_user, p_user, p_how, 'raised', 'proven');
            RETURN 'raised';
        END IF;
        RETURN 'unchanged';
    END IF;

    IF p_how = 'control_plane' THEN
        IF v_holder_standing = 'held' THEN
            UPDATE public.user_emails SET standing = 'unverified' WHERE id = v_holder_id;
            UPDATE public.user_emails SET standing = 'proven' WHERE id = v_mine_id;
            INSERT INTO public.address_claim_log (email_key, claimant_uuid, holder_uuid, how, outcome, detail)
            VALUES (v_key, p_user, v_holder_uuid, p_how, 'outranked',
                    'the control plane asserted the address for another account; the held holder was demoted');
            RETURN 'outranked';
        END IF;
        INSERT INTO public.address_claim_log (email_key, claimant_uuid, holder_uuid, how, outcome, detail)
        VALUES (v_key, p_user, v_holder_uuid, p_how, 'conflict',
                'the control plane asserted an address another account has proven');
        RETURN 'conflict';
    END IF;

    IF p_how IN ('credential', 'staff_seat') THEN
        INSERT INTO public.address_claim_log (email_key, claimant_uuid, holder_uuid, how, outcome, detail)
        VALUES (v_key, p_user, v_holder_uuid, p_how, 'in_use', 'another account holds this address');
        RETURN 'in_use';
    END IF;

    INSERT INTO public.address_claim_log (email_key, claimant_uuid, holder_uuid, how, outcome, detail)
    VALUES (v_key, p_user, v_holder_uuid, p_how, 'not_verified',
            'another account holds this address; the operator can reassign it to the account that proved it');
    RETURN 'not_verified';
END
$$;
ALTER FUNCTION public.address_claim(uuid, text, text) OWNER TO nosdesk_address_gate;

-- The gate role holds what address_claim needs and nothing else: it reads the
-- claimant and holders, moves standing, and writes the claim log.
GRANT SELECT ON TABLE public.users TO nosdesk_address_gate;
GRANT SELECT ON TABLE public.user_emails TO nosdesk_address_gate;
GRANT UPDATE (standing) ON TABLE public.user_emails TO nosdesk_address_gate;
GRANT INSERT ON TABLE public.address_claim_log TO nosdesk_address_gate;
GRANT USAGE ON SEQUENCE public.address_claim_log_id_seq TO nosdesk_address_gate;

REVOKE ALL ON FUNCTION public.address_claim(uuid, text, text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION public.address_claim(uuid, text, text) TO nosdesk_app, nosdesk_admin;
REVOKE ALL ON FUNCTION public.address_lock(text[]) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION public.address_lock(text[]) TO nosdesk_app, nosdesk_admin;
