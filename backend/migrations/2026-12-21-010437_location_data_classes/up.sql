-- What Location's tables hold about people, for the data class registry.
--
-- The registry arrived after Location's tables were written, so their
-- entries come here, in one place, whichever ran first.
--
-- A place is the workspace's own record: its name, address, pin and notes
-- are content, and so are a ticket's copy of an address and the name paths a
-- move and a stand-in keep. Someone's home among them is identity in fact
-- but not by column, so the registry can't say it. The erasure does: it
-- cuts a person's home and every copy of it to its suburb
-- (`repository::places::erasure`), and the canary sweep
-- (`tests/it/person_data_canary.rs`) holds it to that. The audit triggers
-- leave the addresses out by their own arguments.
--
-- `site_contacts` says who to reach at a site: a row about the person, which
-- goes with them.

INSERT INTO public.data_class_table_entries (table_name, class, subject) VALUES
    ('sites', 'content', NULL),
    ('site_locations', 'content', NULL),
    ('site_contacts', 'identity', ARRAY['user_uuid']),
    ('ticket_places', 'content', NULL),
    ('asset_moves', 'content', NULL),
    ('asset_standins', 'content', NULL),
    ('clients', 'content', NULL),
    ('client_domains', 'content', NULL);

INSERT INTO public.data_class_column_entries (table_name, column_name, class) VALUES
    ('sites', 'name', 'content'),
    ('sites', 'code', 'content'),
    ('sites', 'kind', 'content'),
    ('sites', 'status', 'content'),
    ('sites', 'street', 'content'),
    ('sites', 'city', 'content'),
    ('sites', 'region', 'content'),
    ('sites', 'postal_code', 'content'),
    ('sites', 'country', 'content'),
    ('sites', 'geocode_precision', 'content'),
    ('sites', 'geocode_source', 'content'),
    ('sites', 'geocoded_hash', 'content'),
    ('sites', 'address_hash', 'content'),
    ('sites', 'time_zone', 'content'),
    ('sites', 'notes', 'content'),
    ('sites', 'external_ref', 'content'),
    ('sites', 'source', 'content'),
    ('sites', 'import_job_id', 'content'),
    ('site_locations', 'name', 'content'),
    ('site_locations', 'kind', 'content'),
    ('site_locations', 'notes', 'content'),
    -- What the contact is for (primary, after hours, keys), not who.
    ('site_contacts', 'role', 'content'),
    ('ticket_places', 'label', 'content'),
    ('ticket_places', 'street', 'content'),
    ('ticket_places', 'city', 'content'),
    ('ticket_places', 'region', 'content'),
    ('ticket_places', 'postal_code', 'content'),
    ('ticket_places', 'country', 'content'),
    ('ticket_places', 'geocode_precision', 'content'),
    ('ticket_places', 'geocode_source', 'content'),
    ('ticket_places', 'geocoded_hash', 'content'),
    ('ticket_places', 'address_hash', 'content'),
    ('ticket_places', 'origin', 'content'),
    ('ticket_places', 'origin_type', 'content'),
    ('asset_moves', 'from_label', 'content'),
    ('asset_moves', 'to_label', 'content'),
    ('asset_moves', 'reason', 'content'),
    ('asset_moves', 'note', 'content'),
    ('asset_moves', 'source', 'content'),
    ('asset_moves', 'import_job_id', 'content'),
    ('asset_standins', 'standin_label', 'content'),
    ('asset_standins', 'place_label', 'content'),
    ('asset_standins', 'end_reason', 'content'),
    ('asset_standins', 'standin_status_before', 'content'),
    ('asset_standins', 'notes', 'content'),
    ('asset_standins', 'source', 'content'),
    ('clients', 'name', 'content'),
    ('clients', 'code', 'content'),
    ('clients', 'notes', 'content'),
    ('clients', 'external_ref', 'content'),
    ('clients', 'source', 'content'),
    ('clients', 'import_job_id', 'content'),
    ('client_domains', 'domain', 'content'),
    -- How someone came to belong to their client: a fixed vocabulary, as the
    -- other `source` columns of the person store are.
    ('user_profiles', 'client_source', 'content'),
    -- How a pin was found says nothing of whose it is; a hash of someone's
    -- address does.
    ('user_addresses', 'geocode_precision', 'content'),
    ('user_addresses', 'geocode_source', 'content'),
    ('user_addresses', 'geocoded_hash', 'identity'),
    ('user_addresses', 'address_hash', 'identity');

-- No site takes an erased person as its contact.
SELECT public.person_install_erased_guards();
-- Every user column of a workspace table keeps a contact in its home.
SELECT public.address_install_contact_guards();
