DELETE FROM public.data_class_column_entries
    WHERE table_name = 'user_preferences' AND column_name = 'currency_code';
ALTER TABLE public.user_preferences DROP COLUMN IF EXISTS currency_code;
