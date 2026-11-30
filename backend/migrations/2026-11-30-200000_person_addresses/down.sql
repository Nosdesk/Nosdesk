-- Best effort: contacts get their home's rows back as their own addresses,
-- and the kinds, workspace records and their rules go. Seats the migration
-- added stay (removed requester seats grant nothing).

DROP TRIGGER IF EXISTS user_emails_contact_guard ON public.user_emails;
DROP TRIGGER IF EXISTS user_auth_identities_contact_guard ON public.user_auth_identities;
DROP TRIGGER IF EXISTS passkey_credentials_contact_guard ON public.passkey_credentials;
DROP TRIGGER IF EXISTS workspace_members_contact_guard ON public.workspace_members;
DROP TRIGGER IF EXISTS person_addresses_own_from_user_emails ON public.user_emails;
DROP TRIGGER IF EXISTS person_addresses_own_from_seat ON public.workspace_members;
DROP TRIGGER IF EXISTS person_addresses_own_from_claim ON public.users;
DROP TRIGGER IF EXISTS users_kind_guard ON public.users;
DROP TRIGGER IF EXISTS users_claim_reason_check ON public.users;

DO $$
DECLARE
    t record;
BEGIN
    FOR t IN SELECT DISTINCT c.relname FROM pg_trigger g JOIN pg_class c ON c.oid = g.tgrelid
             WHERE g.tgname = 'contact_reference_guard' LOOP
        EXECUTE format('DROP TRIGGER contact_reference_guard ON public.%I', t.relname);
    END LOOP;
END
$$;

ALTER TABLE public.user_emails DISABLE TRIGGER user_emails_standing_gate;
INSERT INTO public.user_emails (user_uuid, email, email_type, is_primary, is_verified, source, created_at)
SELECT pa.user_uuid, pa.email, 'personal', pa.is_mail_address, pa.trust <> 'none', pa.source, pa.created_at
FROM public.person_addresses pa
JOIN public.users u ON u.uuid = pa.user_uuid
WHERE u.claimed_at IS NULL AND pa.workspace_id = u.home_workspace_id
ON CONFLICT DO NOTHING;
ALTER TABLE public.user_emails ENABLE TRIGGER user_emails_standing_gate;

DROP TRIGGER IF EXISTS person_addresses_person_guard ON public.person_addresses;
DROP FUNCTION IF EXISTS public.person_addresses_person_guard();
DROP FUNCTION IF EXISTS public.person_of_workspace(integer, uuid);
DROP FUNCTION IF EXISTS public.address_install_contact_guards();
DROP FUNCTION IF EXISTS public.address_user_columns();
DROP FUNCTION IF EXISTS public.address_loose_user_columns();
DROP FUNCTION IF EXISTS public.contact_reference_guard();
DROP FUNCTION IF EXISTS public.contact_global_guard();
DROP FUNCTION IF EXISTS public.workspace_members_contact_guard();
DROP FUNCTION IF EXISTS public.person_addresses_own_trigger();
DROP FUNCTION IF EXISTS public.person_addresses_sync_own_all(uuid);
DROP FUNCTION IF EXISTS public.person_addresses_sync_own(uuid, integer);
DROP FUNCTION IF EXISTS public.address_promote(uuid, text);
DROP FUNCTION IF EXISTS public.absorb_pending_guard() CASCADE;
DROP FUNCTION IF EXISTS public.users_claim_reason_check();
DROP FUNCTION IF EXISTS public.users_kind_guard();

DROP TABLE IF EXISTS public.absorb_pending;
DROP TABLE IF EXISTS public.person_addresses;

ALTER TABLE public.active_sessions DROP COLUMN IF EXISTS proven_by,
    DROP COLUMN IF EXISTS workspace_id;

ALTER TABLE public.users
    DROP CONSTRAINT IF EXISTS users_kind_check,
    DROP CONSTRAINT IF EXISTS users_claim_reason_set_check,
    DROP CONSTRAINT IF EXISTS users_shared_is_contact_check,
    DROP COLUMN IF EXISTS home_workspace_id,
    DROP COLUMN IF EXISTS claimed_at,
    DROP COLUMN IF EXISTS claim_reason,
    DROP COLUMN IF EXISTS absorbed_into,
    DROP COLUMN IF EXISTS is_shared;

CREATE OR REPLACE FUNCTION public.address_is_account(p_user uuid) RETURNS boolean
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
DROP FUNCTION IF EXISTS public.account_reason_ok(uuid, text);
DROP FUNCTION IF EXISTS public.account_has_reason(uuid);
DROP FUNCTION IF EXISTS public.has_global_identity(uuid);
DROP FUNCTION IF EXISTS public.has_local_password(uuid);

-- Microsoft identities were global before: the directory's go back, except
-- where a global row for the same Microsoft id stands already.
UPDATE public.user_auth_identities i
SET workspace_id = NULL
WHERE i.provider_type = 'microsoft' AND i.workspace_id IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM public.user_auth_identities o
                  WHERE o.provider_type = 'microsoft' AND o.workspace_id IS NULL
                    AND o.external_id = i.external_id)
  AND i.id = (SELECT min(d.id) FROM public.user_auth_identities d
              WHERE d.provider_type = 'microsoft' AND d.workspace_id IS NOT NULL
                AND d.external_id = i.external_id);

-- Before contacts one address's exact text had one holder. Contacts of
-- different workspaces may share one now; the rollback stops here, changing
-- nothing, until an operator settles them.
DO $$
DECLARE
    v_shared text;
BEGIN
    SELECT string_agg(email, ', ' ORDER BY email) INTO v_shared
    FROM (SELECT email FROM public.user_emails GROUP BY email HAVING count(*) > 1
          ORDER BY email LIMIT 20) d;
    IF v_shared IS NOT NULL THEN
        RAISE EXCEPTION 'cannot roll back contacts: more than one person holds each of these addresses (for example contacts of different workspaces): %', v_shared
            USING HINT = 'Merge or remove the duplicate people, then run the rollback again.';
    END IF;
END
$$;
ALTER TABLE public.user_emails ADD CONSTRAINT user_emails_email_key UNIQUE (email);

DELETE FROM public.address_migration_review
WHERE action NOT IN ('collapsed', 'demoted_deleted', 'demoted_conflict');
ALTER TABLE public.address_migration_review
    DROP CONSTRAINT address_migration_review_action_check,
    ADD CONSTRAINT address_migration_review_action_check
        CHECK (action IN ('collapsed', 'demoted_deleted', 'demoted_conflict')),
    DROP COLUMN workspace_id;
