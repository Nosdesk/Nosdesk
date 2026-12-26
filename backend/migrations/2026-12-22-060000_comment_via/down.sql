DELETE FROM public.data_class_column_entries
    WHERE table_name = 'comments' AND column_name = 'via';
ALTER TABLE public.comments DROP COLUMN IF EXISTS via;
