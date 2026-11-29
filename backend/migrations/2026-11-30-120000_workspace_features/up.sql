-- How present each switchable feature is in a workspace, as its admins chose.
--
-- One row per choice. No row means the feature's declared default, which for
-- every feature that existed before this table is what the workspace already
-- had, so nothing is backfilled and an upgraded workspace changes nothing.
-- New workspaces get an `sla = off` row when they are seeded.
--
-- The CHECK allows three states so a feature that needs all three can have
-- them; which states each feature takes is the application's registry
-- (`models::workspace_features::Feature`). An area is shown or tucked, an
-- engine (SLA) is shown, meaning on, or off.

CREATE TABLE public.workspace_features (
    workspace_id integer     NOT NULL
                 DEFAULT (NULLIF(current_setting('app.workspace_id', true), ''))::integer
                 REFERENCES public.workspaces(id) ON DELETE CASCADE,
    feature      text        NOT NULL
                 CONSTRAINT workspace_features_feature_check CHECK (feature ~ '^[a-z][a-z0-9_.]*$'),
    state        text        NOT NULL
                 CONSTRAINT workspace_features_state_check
                 CHECK (state IN ('shown', 'tucked', 'off')),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    updated_by   uuid        REFERENCES public.users(uuid) ON DELETE SET NULL,
    PRIMARY KEY (workspace_id, feature)
);
ALTER TABLE public.workspace_features OWNER TO nosdesk_admin;

ALTER TABLE public.workspace_features ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.workspace_features FORCE ROW LEVEL SECURITY;
CREATE POLICY workspace_features_workspace_isolation ON public.workspace_features
    USING (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer)
    WITH CHECK (workspace_id = (NULLIF(current_setting('app.workspace_id', true), ''))::integer);

GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE public.workspace_features TO nosdesk_app;

-- The workspace is the audit row's own column, so the feature names the row.
CREATE TRIGGER tr_audit_workspace_features AFTER INSERT OR DELETE OR UPDATE
    ON public.workspace_features
    FOR EACH ROW EXECUTE FUNCTION public.audit_log_trigger('feature');
