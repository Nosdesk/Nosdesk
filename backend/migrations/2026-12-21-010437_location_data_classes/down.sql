DROP TRIGGER IF EXISTS refuse_erased_person ON public.site_contacts;
DELETE FROM public.data_class_column_entries
    WHERE (table_name, column_name) IN (
        ('user_profiles', 'client_source'),
        ('user_addresses', 'geocode_precision'),
        ('user_addresses', 'geocode_source'),
        ('user_addresses', 'geocoded_hash'),
        ('user_addresses', 'address_hash'));
DELETE FROM public.data_class_table_entries
    WHERE table_name IN ('sites', 'site_locations', 'site_contacts', 'ticket_places',
                         'asset_moves', 'asset_standins', 'clients', 'client_domains');
