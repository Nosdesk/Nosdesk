-- Microsoft Graph group -> workspace role mappings, one row per workspace.
-- Mirrors the `role_mappings` list that LDAP keeps in
-- workspace_ldap_settings.group_config. Each entry names a Graph group by its
-- Entra object ID (immutable) and the role its members get.

CREATE TABLE public.workspace_graph_role_mappings (
    workspace_id integer DEFAULT (NULLIF(current_setting('app.workspace_id'::text, true), ''::text))::integer NOT NULL,
    role_mappings jsonb DEFAULT '[]'::jsonb NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT workspace_graph_role_mappings_pkey PRIMARY KEY (workspace_id)
);
ALTER TABLE ONLY public.workspace_graph_role_mappings
    ADD CONSTRAINT workspace_graph_role_mappings_workspace_id_fkey
    FOREIGN KEY (workspace_id) REFERENCES public.workspaces(id) ON DELETE CASCADE;
ALTER TABLE ONLY public.workspace_graph_role_mappings FORCE ROW LEVEL SECURITY;
ALTER TABLE public.workspace_graph_role_mappings OWNER TO nosdesk_admin;
ALTER TABLE public.workspace_graph_role_mappings ENABLE ROW LEVEL SECURITY;
CREATE POLICY workspace_graph_role_mappings_workspace_isolation ON public.workspace_graph_role_mappings
    USING ((workspace_id = (NULLIF(current_setting('app.workspace_id'::text, true), ''::text))::integer))
    WITH CHECK ((workspace_id = (NULLIF(current_setting('app.workspace_id'::text, true), ''::text))::integer));
GRANT SELECT, INSERT, DELETE, UPDATE ON TABLE public.workspace_graph_role_mappings TO nosdesk_app;
CREATE TRIGGER set_updated_at BEFORE UPDATE ON public.workspace_graph_role_mappings
    FOR EACH ROW EXECUTE FUNCTION public.diesel_set_updated_at();
CREATE TRIGGER tr_audit_workspace_graph_role_mappings
    AFTER INSERT OR DELETE OR UPDATE ON public.workspace_graph_role_mappings
    FOR EACH ROW EXECUTE FUNCTION public.audit_log_trigger('workspace_id');

INSERT INTO public.data_class_table_entries (table_name, class)
    VALUES ('workspace_graph_role_mappings', 'content');
INSERT INTO public.data_class_column_entries (table_name, column_name, class)
    VALUES ('workspace_graph_role_mappings', 'role_mappings', 'content');
