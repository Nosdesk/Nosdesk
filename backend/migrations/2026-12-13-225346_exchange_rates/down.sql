DELETE FROM public.data_class_column_entries
    WHERE (table_name, column_name) = ('site_settings', 'exchange_rates');
DELETE FROM public.data_class_table_entries
    WHERE table_name IN ('exchange_rates', 'workspace_exchange_rates');
ALTER TABLE public.site_settings DROP COLUMN exchange_rates;
DROP TABLE public.workspace_exchange_rates;
DROP TABLE public.exchange_rates;
