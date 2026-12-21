DROP FUNCTION public.person_erase_withheld_rows(uuid);
CREATE OR REPLACE FUNCTION public.auto_create_user_preferences() RETURNS trigger
    LANGUAGE plpgsql
    AS $$
BEGIN
    INSERT INTO user_preferences (user_uuid)
    VALUES (NEW.uuid)
    ON CONFLICT (user_uuid) DO NOTHING;
    RETURN NEW;
END;
$$;
DROP TABLE public.erasure_ledger;
DROP TABLE public.person_holds;
DELETE FROM public.data_class_table_entries WHERE table_name IN ('erasure_ledger', 'person_holds');
DELETE FROM public.data_class_column_entries
WHERE (table_name, column_name) IN (('site_settings', 'erasure_requested_tickets'),
                                    ('data_class_table_entries', 'subject'));
ALTER TABLE public.site_settings DROP COLUMN erasure_requested_tickets;
DO $$
DECLARE
    t record;
BEGIN
    FOR t IN SELECT tgrelid::regclass AS rel FROM pg_trigger WHERE tgname = 'refuse_erased_person' LOOP
        EXECUTE format('DROP TRIGGER refuse_erased_person ON %s', t.rel);
    END LOOP;
END
$$;
DROP FUNCTION public.person_install_erased_guards();
DROP FUNCTION public.refuse_erased_person();
DROP TRIGGER users_erased_guard ON public.users;
DROP FUNCTION public.users_erased_guard();
DROP FUNCTION public.data_class_subjects();
ALTER TABLE public.data_class_table_entries DROP CONSTRAINT data_class_table_entries_subject_check;
ALTER TABLE public.data_class_table_entries DROP COLUMN subject;
ALTER TABLE public.users DROP COLUMN erased_at;
