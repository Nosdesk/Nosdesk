DELETE FROM public.data_class_column_entries WHERE table_name = 'workspace_graph_role_mappings';
DELETE FROM public.data_class_table_entries WHERE table_name = 'workspace_graph_role_mappings';
DROP TABLE public.workspace_graph_role_mappings;
