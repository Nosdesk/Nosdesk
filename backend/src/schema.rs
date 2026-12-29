// @generated automatically by Diesel CLI.

pub mod sql_types {
    #[derive(diesel::query_builder::QueryId, Clone, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "documentation_status"))]
    pub struct DocumentationStatus;

    #[derive(diesel::query_builder::QueryId, Clone, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "project_status"))]
    pub struct ProjectStatus;

    #[derive(diesel::query_builder::QueryId, Clone, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "rule_application_status"))]
    pub struct RuleApplicationStatus;

    #[derive(diesel::query_builder::QueryId, Clone, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "rule_state"))]
    pub struct RuleState;

    #[derive(diesel::query_builder::QueryId, Clone, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "rule_trigger_kind"))]
    pub struct RuleTriggerKind;

    #[derive(diesel::query_builder::QueryId, Clone, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "sync_aggregate"))]
    pub struct SyncAggregate;

    #[derive(diesel::query_builder::QueryId, Clone, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "sync_op"))]
    pub struct SyncOp;

    #[derive(diesel::query_builder::QueryId, Clone, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "ticket_priority"))]
    pub struct TicketPriority;

    #[derive(diesel::query_builder::QueryId, Clone, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "workflow_state_category"))]
    pub struct WorkflowStateCategory;
}

diesel::table! {
    absorb_pending (workspace_id, contact_uuid) {
        workspace_id -> Int4,
        contact_uuid -> Uuid,
        account_uuid -> Uuid,
        email_key -> Text,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    active_sessions (id) {
        id -> Int4,
        user_uuid -> Uuid,
        #[max_length = 255]
        device_name -> Nullable<Varchar>,
        ip_address -> Nullable<Inet>,
        user_agent -> Nullable<Text>,
        #[max_length = 255]
        location -> Nullable<Varchar>,
        created_at -> Timestamptz,
        last_active -> Timestamptz,
        expires_at -> Timestamptz,
        session_id -> Uuid,
        oidc_id_token -> Nullable<Text>,
        confirmed_at -> Nullable<Timestamptz>,
        scope_ticket_id -> Nullable<Int4>,
        provider_amr -> Nullable<Array<Nullable<Text>>>,
        workspace_id -> Nullable<Int4>,
        proven_by -> Text,
    }
}

diesel::table! {
    address_claim_log (id) {
        id -> Int8,
        email_key -> Text,
        claimant_uuid -> Nullable<Uuid>,
        holder_uuid -> Nullable<Uuid>,
        how -> Text,
        outcome -> Text,
        detail -> Nullable<Text>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    address_migration_review (id) {
        id -> Int8,
        action -> Text,
        user_uuid -> Uuid,
        user_email_id -> Nullable<Int4>,
        email -> Nullable<Text>,
        email_key -> Nullable<Text>,
        standing_before -> Nullable<Text>,
        standing_after -> Nullable<Text>,
        kept_user_uuid -> Nullable<Uuid>,
        kept_email_id -> Nullable<Int4>,
        reason -> Text,
        row_data -> Nullable<Jsonb>,
        created_at -> Timestamptz,
        workspace_id -> Nullable<Int4>,
    }
}

diesel::table! {
    api_tokens (id) {
        id -> Int4,
        uuid -> Uuid,
        #[max_length = 64]
        token_hash -> Varchar,
        #[max_length = 8]
        token_prefix -> Varchar,
        user_uuid -> Uuid,
        #[max_length = 255]
        name -> Varchar,
        scopes -> Nullable<Array<Nullable<Text>>>,
        created_at -> Timestamptz,
        created_by -> Uuid,
        expires_at -> Nullable<Timestamptz>,
        revoked_at -> Nullable<Timestamptz>,
        last_used_at -> Nullable<Timestamptz>,
        last_used_ip -> Nullable<Inet>,
        workspace_id -> Int4,
        #[max_length = 32]
        role_ceiling -> Nullable<Varchar>,
        #[max_length = 32]
        platform_role_ceiling -> Nullable<Varchar>,
    }
}

diesel::table! {
    article_content_revisions (id) {
        id -> Int4,
        article_content_id -> Int4,
        revision_number -> Int4,
        yjs_state_vector -> Bytea,
        yjs_document_content -> Bytea,
        contributed_by -> Array<Nullable<Uuid>>,
        created_at -> Timestamptz,
        workspace_id -> Int4,
    }
}

diesel::table! {
    article_contents (id) {
        id -> Int4,
        ticket_id -> Nullable<Int4>,
        current_revision_number -> Int4,
        created_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        updated_at -> Timestamptz,
        updated_by -> Nullable<Uuid>,
        yjs_state_vector -> Nullable<Bytea>,
        yjs_document -> Nullable<Bytea>,
        yjs_client_id -> Nullable<Int8>,
        workspace_id -> Int4,
        fence_token -> Nullable<Int8>,
    }
}

diesel::table! {
    asset_audits (id) {
        id -> Int8,
        asset_id -> Int4,
        counted_quantity -> Numeric,
        previous_quantity -> Numeric,
        delta -> Numeric,
        notes -> Nullable<Text>,
        recorded_by -> Nullable<Uuid>,
        recorded_at -> Timestamptz,
        workspace_id -> Int4,
    }
}

diesel::table! {
    asset_directory_memberships (asset_id, group_id) {
        asset_id -> Int4,
        group_id -> Int4,
        created_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        #[max_length = 50]
        external_source -> Nullable<Varchar>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    asset_disposals (id) {
        id -> Int4,
        asset_id -> Int4,
        lifecycle_event_id -> Nullable<Int4>,
        #[max_length = 16]
        sanitization_method -> Varchar,
        data_bearing -> Bool,
        certificate_file_id -> Nullable<Int4>,
        itad_vendor -> Nullable<Text>,
        notes -> Nullable<Text>,
        actor_uuid -> Nullable<Uuid>,
        occurred_at -> Timestamptz,
        workspace_id -> Int4,
    }
}

diesel::table! {
    asset_group_assignments (group_id, asset_id) {
        group_id -> Int4,
        asset_id -> Int4,
        added_at -> Timestamptz,
        added_by -> Nullable<Uuid>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    asset_groups (id) {
        id -> Int4,
        uuid -> Uuid,
        #[max_length = 255]
        name -> Varchar,
        description -> Nullable<Text>,
        #[max_length = 7]
        color -> Nullable<Varchar>,
        display_order -> Int4,
        archived_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    asset_kinds (id) {
        id -> Int4,
        #[max_length = 64]
        slug -> Varchar,
        #[max_length = 255]
        label -> Varchar,
        description -> Nullable<Text>,
        #[max_length = 64]
        icon -> Nullable<Varchar>,
        attribute_schema -> Jsonb,
        sort_order -> Int4,
        is_builtin -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        #[max_length = 16]
        category -> Varchar,
        workspace_id -> Int4,
        field_order -> Array<Nullable<Text>>,
    }
}

diesel::table! {
    asset_lifecycle_events (id) {
        id -> Int4,
        asset_id -> Int4,
        #[max_length = 32]
        from_status -> Nullable<Varchar>,
        #[max_length = 32]
        to_status -> Varchar,
        reason -> Nullable<Text>,
        ticket_id -> Nullable<Int4>,
        metadata -> Jsonb,
        actor_uuid -> Nullable<Uuid>,
        occurred_at -> Timestamptz,
        workspace_id -> Int4,
        from_status_id -> Nullable<Int4>,
        to_status_id -> Nullable<Int4>,
    }
}

diesel::table! {
    asset_loans (id) {
        id -> Int4,
        asset_id -> Int4,
        borrower_user_uuid -> Nullable<Uuid>,
        loaned_at -> Timestamptz,
        due_back -> Nullable<Date>,
        returned_at -> Nullable<Timestamptz>,
        ticket_id -> Nullable<Int4>,
        #[max_length = 32]
        status_before -> Varchar,
        notes -> Nullable<Text>,
        actor_uuid -> Nullable<Uuid>,
        returned_by_uuid -> Nullable<Uuid>,
        due_soon_notified_at -> Nullable<Timestamptz>,
        overdue_notified_at -> Nullable<Timestamptz>,
        workspace_id -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        status_id_before -> Nullable<Int4>,
    }
}

diesel::table! {
    asset_media (id) {
        id -> Int4,
        asset_id -> Int4,
        #[max_length = 2048]
        url -> Varchar,
        #[max_length = 255]
        name -> Varchar,
        file_size -> Nullable<Int8>,
        #[max_length = 100]
        mime_type -> Nullable<Varchar>,
        #[max_length = 64]
        checksum -> Nullable<Varchar>,
        #[max_length = 32]
        kind -> Varchar,
        sort_order -> Int4,
        caption -> Nullable<Text>,
        uploaded_by -> Nullable<Uuid>,
        created_at -> Timestamptz,
        workspace_id -> Int4,
        #[max_length = 2048]
        thumbnail_url -> Nullable<Varchar>,
        record_id -> Nullable<Int4>,
    }
}

diesel::table! {
    asset_models (id) {
        id -> Int4,
        manufacturer_id -> Int4,
        #[max_length = 255]
        name -> Varchar,
        #[max_length = 64]
        kind -> Varchar,
        #[max_length = 255]
        part_number -> Nullable<Varchar>,
        default_attributes -> Jsonb,
        notes -> Nullable<Text>,
        workspace_id -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
    }
}

diesel::table! {
    asset_moves (id) {
        id -> Int4,
        workspace_id -> Int4,
        asset_id -> Int4,
        from_site_id -> Nullable<Int4>,
        from_location_id -> Nullable<Int4>,
        to_site_id -> Nullable<Int4>,
        to_location_id -> Nullable<Int4>,
        from_label -> Nullable<Text>,
        to_label -> Nullable<Text>,
        occurred_at -> Timestamptz,
        sets_home -> Bool,
        #[max_length = 16]
        reason -> Varchar,
        standin_id -> Nullable<Int4>,
        ticket_id -> Nullable<Int4>,
        record_id -> Nullable<Int4>,
        loan_id -> Nullable<Int4>,
        note -> Nullable<Text>,
        #[max_length = 16]
        source -> Varchar,
        import_job_id -> Nullable<Uuid>,
        rule_id -> Nullable<Int4>,
        recorded_at -> Timestamptz,
        recorded_by -> Nullable<Uuid>,
    }
}

diesel::table! {
    asset_record_types (id) {
        id -> Int4,
        workspace_id -> Int4,
        #[max_length = 64]
        slug -> Varchar,
        #[max_length = 255]
        label -> Nullable<Varchar>,
        description -> Nullable<Text>,
        #[max_length = 64]
        icon -> Nullable<Varchar>,
        #[max_length = 7]
        color -> Nullable<Varchar>,
        field_schema -> Jsonb,
        field_order -> Array<Nullable<Text>>,
        core_fields -> Jsonb,
        outcomes -> Jsonb,
        applies_to_kinds -> Nullable<Array<Nullable<Text>>>,
        #[max_length = 32]
        opens_with_status -> Nullable<Varchar>,
        is_builtin -> Bool,
        sort_order -> Int4,
        archived_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
    }
}

diesel::table! {
    asset_records (id) {
        id -> Int4,
        workspace_id -> Int4,
        asset_id -> Int4,
        record_type_id -> Int4,
        #[max_length = 255]
        summary -> Nullable<Varchar>,
        notes -> Nullable<Text>,
        occurred_on -> Date,
        occurred_at -> Nullable<Timestamptz>,
        completed_on -> Nullable<Date>,
        completed_at -> Nullable<Timestamptz>,
        #[max_length = 64]
        outcome -> Nullable<Varchar>,
        #[max_length = 255]
        vendor -> Nullable<Varchar>,
        performed_by_uuid -> Nullable<Uuid>,
        #[max_length = 255]
        reference -> Nullable<Varchar>,
        cost_minor -> Nullable<Int8>,
        #[max_length = 3]
        cost_currency -> Nullable<Bpchar>,
        ticket_id -> Nullable<Int4>,
        replacement_asset_id -> Nullable<Int4>,
        holder_uuid -> Nullable<Uuid>,
        #[max_length = 255]
        location -> Nullable<Varchar>,
        #[max_length = 16]
        snapshot_source -> Varchar,
        attributes -> Jsonb,
        plugin_fields -> Jsonb,
        lifecycle_event_id -> Nullable<Int4>,
        schedule_id -> Nullable<Int4>,
        #[max_length = 16]
        source -> Varchar,
        #[max_length = 255]
        source_ref -> Nullable<Varchar>,
        import_job_id -> Nullable<Uuid>,
        rule_id -> Nullable<Int4>,
        recorded_at -> Timestamptz,
        recorded_by -> Nullable<Uuid>,
        updated_at -> Timestamptz,
        updated_by -> Nullable<Uuid>,
        version -> Int4,
        site_id -> Nullable<Int4>,
        location_id -> Nullable<Int4>,
    }
}

diesel::table! {
    asset_standins (id) {
        id -> Int4,
        workspace_id -> Int4,
        original_asset_id -> Int4,
        standin_asset_id -> Nullable<Int4>,
        #[max_length = 255]
        standin_label -> Varchar,
        site_id -> Nullable<Int4>,
        location_id -> Nullable<Int4>,
        place_label -> Nullable<Text>,
        started_at -> Timestamptz,
        ended_at -> Nullable<Timestamptz>,
        #[max_length = 24]
        end_reason -> Nullable<Varchar>,
        #[max_length = 32]
        standin_status_before -> Nullable<Varchar>,
        standin_status_id_before -> Nullable<Int4>,
        record_id -> Nullable<Int4>,
        ticket_id -> Nullable<Int4>,
        loan_id -> Nullable<Int4>,
        notes -> Nullable<Text>,
        #[max_length = 16]
        source -> Varchar,
        started_by -> Nullable<Uuid>,
        ended_by -> Nullable<Uuid>,
        recorded_at -> Timestamptz,
    }
}

diesel::table! {
    asset_statuses (id) {
        id -> Int4,
        workspace_id -> Int4,
        #[max_length = 32]
        category -> Varchar,
        #[max_length = 64]
        slug -> Varchar,
        #[max_length = 64]
        label -> Varchar,
        description -> Nullable<Text>,
        #[max_length = 7]
        color -> Nullable<Varchar>,
        position -> Int4,
        is_default -> Bool,
        applies_to_kinds -> Nullable<Array<Nullable<Text>>>,
        archived_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
    }
}

diesel::table! {
    asset_usage_log (id) {
        id -> Int8,
        asset_id -> Int4,
        ticket_id -> Nullable<Int4>,
        quantity_used -> Numeric,
        #[max_length = 32]
        unit -> Varchar,
        recorded_by -> Nullable<Uuid>,
        recorded_at -> Timestamptz,
        notes -> Nullable<Text>,
        #[max_length = 16]
        event_kind -> Varchar,
        workspace_id -> Int4,
    }
}

diesel::table! {
    assets (id) {
        id -> Int4,
        #[max_length = 255]
        name -> Varchar,
        #[max_length = 255]
        serial_number -> Nullable<Varchar>,
        #[max_length = 255]
        manufacturer -> Nullable<Varchar>,
        #[max_length = 255]
        model -> Nullable<Varchar>,
        #[max_length = 255]
        location -> Nullable<Varchar>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        notes -> Nullable<Text>,
        primary_user_uuid -> Nullable<Uuid>,
        purchase_date -> Nullable<Date>,
        #[max_length = 255]
        asset_tag -> Nullable<Varchar>,
        #[max_length = 64]
        kind -> Varchar,
        attributes -> Jsonb,
        quantity -> Nullable<Numeric>,
        #[max_length = 32]
        unit -> Nullable<Varchar>,
        #[max_length = 32]
        external_sync_source -> Nullable<Varchar>,
        low_stock_threshold -> Nullable<Numeric>,
        workspace_id -> Int4,
        #[max_length = 32]
        status -> Varchar,
        model_id -> Nullable<Int4>,
        managed_by_user_uuid -> Nullable<Uuid>,
        status_id -> Nullable<Int4>,
        purchase_cost_minor -> Nullable<Int8>,
        #[max_length = 3]
        purchase_cost_currency -> Nullable<Bpchar>,
        site_id -> Nullable<Int4>,
        location_id -> Nullable<Int4>,
        home_site_id -> Nullable<Int4>,
        home_location_id -> Nullable<Int4>,
        client_id -> Nullable<Int4>,
    }
}

diesel::table! {
    attachments (id) {
        id -> Int4,
        #[max_length = 2048]
        url -> Varchar,
        #[max_length = 255]
        name -> Varchar,
        file_size -> Nullable<Int8>,
        #[max_length = 100]
        mime_type -> Nullable<Varchar>,
        #[max_length = 64]
        checksum -> Nullable<Varchar>,
        comment_id -> Nullable<Int4>,
        uploaded_by -> Nullable<Uuid>,
        created_at -> Timestamptz,
        transcription -> Nullable<Text>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    audit_log (id, occurred_at) {
        id -> Int8,
        table_name -> Text,
        pk_text -> Text,
        #[max_length = 1]
        op -> Bpchar,
        before_jsonb -> Nullable<Jsonb>,
        after_jsonb -> Nullable<Jsonb>,
        changed_cols -> Nullable<Array<Nullable<Text>>>,
        actor_uuid -> Nullable<Uuid>,
        correlation_id -> Nullable<Uuid>,
        occurred_at -> Timestamptz,
        workspace_id -> Int4,
    }
}

diesel::table! {
    audit_log_default (id, occurred_at) {
        id -> Int8,
        table_name -> Text,
        pk_text -> Text,
        #[max_length = 1]
        op -> Bpchar,
        before_jsonb -> Nullable<Jsonb>,
        after_jsonb -> Nullable<Jsonb>,
        changed_cols -> Nullable<Array<Nullable<Text>>>,
        actor_uuid -> Nullable<Uuid>,
        correlation_id -> Nullable<Uuid>,
        occurred_at -> Timestamptz,
        workspace_id -> Int4,
    }
}

diesel::table! {
    backup_jobs (id) {
        id -> Uuid,
        #[max_length = 20]
        job_type -> Varchar,
        #[max_length = 20]
        status -> Varchar,
        include_sensitive -> Bool,
        file_path -> Nullable<Text>,
        file_size -> Nullable<Int8>,
        error_message -> Nullable<Text>,
        created_by -> Nullable<Uuid>,
        created_at -> Timestamptz,
        completed_at -> Nullable<Timestamptz>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    bug_reports (id) {
        id -> Int8,
        workspace_id -> Int4,
        user_uuid -> Nullable<Uuid>,
        session_id -> Uuid,
        description -> Text,
        url -> Nullable<Text>,
        breadcrumbs -> Jsonb,
        #[max_length = 64]
        build_sha -> Varchar,
        user_agent -> Nullable<Text>,
        viewport -> Nullable<Jsonb>,
        occurred_at -> Timestamptz,
        received_at -> Timestamptz,
        kind -> Text,
        query -> Nullable<Text>,
        state -> Text,
        state_changed_at -> Nullable<Timestamptz>,
        answer -> Nullable<Text>,
        answered_at -> Nullable<Timestamptz>,
        link -> Nullable<Text>,
        release_version -> Nullable<Text>,
    }
}

diesel::table! {
    canned_response_insertions (id) {
        id -> Int8,
        canned_response_id -> Int4,
        user_uuid -> Nullable<Uuid>,
        ticket_id -> Nullable<Int4>,
        inserted_at -> Timestamptz,
        workspace_id -> Int4,
    }
}

diesel::table! {
    canned_responses (id) {
        id -> Int4,
        #[max_length = 255]
        title -> Varchar,
        body -> Text,
        created_by -> Nullable<Uuid>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        workspace_id -> Int4,
    }
}

diesel::table! {
    category_approvers (category_id, user_uuid) {
        category_id -> Int4,
        user_uuid -> Uuid,
        workspace_id -> Int4,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    category_group_visibility (category_id, group_id) {
        category_id -> Int4,
        group_id -> Int4,
        created_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    channel_credentials (id) {
        id -> Int4,
        channel_id -> Int4,
        #[max_length = 64]
        credential_type -> Varchar,
        expires_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        workspace_id -> Int4,
        encrypted_value -> Bytea,
        encrypted_kek_id -> Int2,
    }
}

diesel::table! {
    channel_messages (id) {
        id -> Int8,
        channel_id -> Int4,
        #[max_length = 998]
        external_id -> Varchar,
        #[max_length = 16]
        direction -> Varchar,
        ticket_id -> Nullable<Int4>,
        comment_id -> Nullable<Int4>,
        #[max_length = 998]
        in_reply_to -> Nullable<Varchar>,
        #[max_length = 320]
        from_address -> Nullable<Varchar>,
        author_user_uuid -> Nullable<Uuid>,
        raw_metadata -> Nullable<Jsonb>,
        received_at -> Timestamptz,
        workspace_id -> Int4,
    }
}

diesel::table! {
    channels (id) {
        id -> Int4,
        #[max_length = 64]
        provider -> Varchar,
        #[max_length = 255]
        name -> Varchar,
        enabled -> Bool,
        config -> Jsonb,
        runtime_state -> Jsonb,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        last_polled_at -> Nullable<Timestamptz>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    client_domains (id) {
        id -> Int4,
        workspace_id -> Int4,
        client_id -> Int4,
        #[max_length = 253]
        domain -> Varchar,
        created_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
    }
}

diesel::table! {
    clients (id) {
        id -> Int4,
        workspace_id -> Int4,
        #[max_length = 200]
        name -> Varchar,
        #[max_length = 32]
        code -> Nullable<Varchar>,
        notes -> Nullable<Text>,
        #[max_length = 255]
        external_ref -> Nullable<Varchar>,
        #[max_length = 16]
        source -> Varchar,
        import_job_id -> Nullable<Uuid>,
        archived_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    comment_ticket_references (comment_id, referenced_ticket_id) {
        comment_id -> Int4,
        referenced_ticket_id -> Int4,
        workspace_id -> Int4,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    comments (id) {
        id -> Int4,
        content -> Text,
        ticket_id -> Int4,
        user_uuid -> Uuid,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        is_edited -> Bool,
        edit_count -> Int4,
        channel_metadata -> Nullable<Jsonb>,
        is_internal -> Bool,
        deleted_at -> Nullable<Timestamptz>,
        #[max_length = 16]
        content_format -> Varchar,
        body_text -> Nullable<Text>,
        body_html -> Nullable<Text>,
        new_content -> Nullable<Text>,
        quoted_content -> Nullable<Text>,
        raw_source_uri -> Nullable<Text>,
        workspace_id -> Int4,
        #[max_length = 16]
        render_kind -> Nullable<Varchar>,
        client_id -> Nullable<Uuid>,
        #[max_length = 16]
        via -> Nullable<Varchar>,
    }
}

diesel::table! {
    credential_epochs (user_uuid) {
        user_uuid -> Uuid,
        epoch -> Int4,
        raised_at -> Timestamptz,
    }
}

diesel::table! {
    csp_reports (id) {
        id -> Int8,
        #[max_length = 64]
        dedup_hash -> Bpchar,
        #[max_length = 64]
        effective_directive -> Varchar,
        blocked_uri -> Nullable<Text>,
        source_file -> Nullable<Text>,
        line_number -> Nullable<Int4>,
        column_number -> Nullable<Int4>,
        document_uri -> Text,
        referrer -> Nullable<Text>,
        #[max_length = 64]
        violated_directive -> Nullable<Varchar>,
        original_policy -> Nullable<Text>,
        #[max_length = 16]
        disposition -> Varchar,
        user_agent -> Nullable<Text>,
        user_uuid -> Nullable<Uuid>,
        occurrence_count -> Int4,
        first_seen_at -> Timestamptz,
        last_seen_at -> Timestamptz,
        workspace_id -> Int4,
    }
}

diesel::table! {
    cycle_tickets (cycle_id, ticket_id) {
        cycle_id -> Int4,
        ticket_id -> Int4,
        added_at -> Timestamptz,
        added_by -> Nullable<Uuid>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    cycles (id) {
        id -> Int4,
        uuid -> Uuid,
        project_id -> Int4,
        #[max_length = 120]
        name -> Varchar,
        start_at -> Nullable<Timestamptz>,
        end_at -> Nullable<Timestamptz>,
        #[max_length = 20]
        state -> Varchar,
        completion_snapshot -> Nullable<Jsonb>,
        completed_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        archived_at -> Nullable<Timestamptz>,
        created_by -> Nullable<Uuid>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    data_class_column_entries (table_name, column_name) {
        table_name -> Text,
        column_name -> Text,
        class -> Text,
    }
}

diesel::table! {
    data_class_table_entries (table_name) {
        table_name -> Text,
        class -> Text,
        subject -> Nullable<Array<Nullable<Text>>>,
    }
}

diesel::table! {
    documentation_collection_pages (collection_id, page_id) {
        collection_id -> Int4,
        page_id -> Int4,
        created_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    documentation_collection_visibility (id) {
        collection_id -> Int4,
        group_id -> Nullable<Int4>,
        created_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        id -> Int4,
        user_uuid -> Nullable<Uuid>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    documentation_collections (id) {
        id -> Int4,
        uuid -> Uuid,
        #[max_length = 255]
        name -> Varchar,
        #[max_length = 255]
        slug -> Varchar,
        description -> Nullable<Text>,
        #[max_length = 50]
        icon -> Nullable<Varchar>,
        #[max_length = 7]
        color -> Nullable<Varchar>,
        is_system -> Bool,
        created_by -> Nullable<Uuid>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        display_order -> Int4,
        description_yjs -> Nullable<Bytea>,
        description_state_vector -> Nullable<Bytea>,
        description_text -> Nullable<Text>,
        hide_titles_from_non_members -> Bool,
        workspace_id -> Int4,
        fence_token -> Nullable<Int8>,
        require_verification -> Bool,
        restricted -> Bool,
    }
}

diesel::table! {
    documentation_page_embeddings (source_page_id, target_page_id) {
        source_page_id -> Int4,
        target_page_id -> Int4,
        created_at -> Timestamp,
        workspace_id -> Int4,
    }
}

diesel::table! {
    documentation_page_tickets (page_id, ticket_id) {
        page_id -> Int4,
        ticket_id -> Int4,
        #[max_length = 32]
        link_type -> Varchar,
        created_by -> Nullable<Uuid>,
        created_at -> Timestamptz,
        workspace_id -> Int4,
    }
}

diesel::table! {
    documentation_page_visibility (id) {
        page_id -> Int4,
        group_id -> Nullable<Int4>,
        created_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        id -> Int4,
        user_uuid -> Nullable<Uuid>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use super::sql_types::DocumentationStatus;

    documentation_pages (id) {
        id -> Int4,
        uuid -> Uuid,
        #[max_length = 255]
        title -> Varchar,
        #[max_length = 255]
        slug -> Varchar,
        #[max_length = 50]
        icon -> Nullable<Varchar>,
        #[max_length = 2048]
        cover_image -> Nullable<Varchar>,
        status -> DocumentationStatus,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Uuid,
        last_edited_by -> Uuid,
        parent_id -> Nullable<Int4>,
        display_order -> Nullable<Int4>,
        is_public -> Bool,
        is_template -> Bool,
        archived_at -> Nullable<Timestamptz>,
        yjs_state_vector -> Nullable<Bytea>,
        yjs_document -> Nullable<Bytea>,
        yjs_client_id -> Nullable<Int8>,
        has_unsaved_changes -> Bool,
        deleted_at -> Nullable<Timestamptz>,
        verified_by -> Nullable<Uuid>,
        verified_at -> Nullable<Timestamptz>,
        verify_interval_days -> Nullable<Int4>,
        workspace_id -> Int4,
        fence_token -> Nullable<Int8>,
        restricted -> Bool,
    }
}

diesel::table! {
    documentation_revisions (id) {
        id -> Int4,
        page_id -> Int4,
        revision_number -> Int4,
        #[max_length = 255]
        title -> Varchar,
        yjs_document_snapshot -> Bytea,
        yjs_state_vector -> Bytea,
        created_at -> Timestamptz,
        created_by -> Uuid,
        change_summary -> Nullable<Text>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    documentation_starred_pages (id) {
        id -> Int4,
        user_uuid -> Uuid,
        page_id -> Int4,
        created_at -> Timestamptz,
        workspace_id -> Int4,
    }
}

diesel::table! {
    documentation_subscriptions (id) {
        id -> Int4,
        user_uuid -> Uuid,
        page_id -> Int4,
        created_at -> Timestamptz,
        workspace_id -> Int4,
    }
}

diesel::table! {
    email_suppressions (workspace_id, email) {
        email -> Text,
        reason -> Text,
        bounce_diagnostic -> Nullable<Text>,
        bounce_count -> Int4,
        created_at -> Timestamptz,
        last_seen_at -> Timestamptz,
        metadata -> Jsonb,
        workspace_id -> Int4,
    }
}

diesel::table! {
    erasure_ledger (id) {
        id -> Int8,
        workspace_id -> Int4,
        person_uuid -> Nullable<Uuid>,
        scope -> Text,
        basis -> Text,
        actor_uuid -> Nullable<Uuid>,
        erased_at -> Timestamptz,
        engine_version -> Int4,
        address_hashes -> Nullable<Array<Nullable<Text>>>,
        key_id -> Text,
        certificate -> Jsonb,
        keys_expire_at -> Timestamptz,
        cleanup -> Nullable<Jsonb>,
        cleaned_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    exchange_rates (source, rate_date, base, quote) {
        rate_date -> Date,
        #[max_length = 3]
        base -> Bpchar,
        #[max_length = 3]
        quote -> Bpchar,
        rate -> Numeric,
        source -> Text,
        fetched_at -> Timestamptz,
    }
}

diesel::table! {
    group_includes (parent_group_id, child_group_id) {
        parent_group_id -> Int4,
        child_group_id -> Int4,
        created_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    groups (id) {
        id -> Int4,
        uuid -> Uuid,
        #[max_length = 255]
        name -> Varchar,
        description -> Nullable<Text>,
        #[max_length = 7]
        color -> Nullable<Varchar>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        #[max_length = 255]
        external_id -> Nullable<Varchar>,
        #[max_length = 50]
        external_source -> Nullable<Varchar>,
        #[max_length = 50]
        group_type -> Nullable<Varchar>,
        mail_enabled -> Bool,
        security_enabled -> Bool,
        last_synced_at -> Nullable<Timestamptz>,
        sync_enabled -> Bool,
        workspace_id -> Int4,
    }
}

diesel::table! {
    idempotency_keys (key) {
        key -> Text,
        response_body -> Jsonb,
        response_status -> Int2,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    import_jobs (id) {
        id -> Uuid,
        #[max_length = 32]
        job_type -> Varchar,
        #[max_length = 32]
        status -> Varchar,
        #[max_length = 255]
        filename -> Varchar,
        file_path -> Text,
        created_by -> Nullable<Uuid>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        completed_at -> Nullable<Timestamptz>,
        summary -> Nullable<Jsonb>,
        records_committed -> Nullable<Int4>,
        error_message -> Nullable<Text>,
        workspace_id -> Int4,
        source -> Nullable<Jsonb>,
        mapping -> Nullable<Jsonb>,
        options -> Nullable<Jsonb>,
        row_results -> Nullable<Jsonb>,
        answers -> Nullable<Jsonb>,
        record_ids -> Nullable<Jsonb>,
        pruned_at -> Nullable<Timestamptz>,
        removed_at -> Nullable<Timestamptz>,
        removed_by -> Nullable<Uuid>,
        remove_result -> Nullable<Jsonb>,
        upload_of -> Nullable<Uuid>,
        restore_of -> Nullable<Uuid>,
        step_id -> Nullable<Uuid>,
    }
}

diesel::table! {
    import_source_ids (workspace_id, source, source_scope, entity, source_id) {
        workspace_id -> Int4,
        #[max_length = 32]
        source -> Varchar,
        source_scope -> Text,
        #[max_length = 16]
        entity -> Varchar,
        source_id -> Text,
        target_id -> Text,
        job_id -> Uuid,
        source_updated_at -> Nullable<Timestamptz>,
        written_at -> Timestamptz,
    }
}

diesel::table! {
    import_value_answers (id) {
        id -> Uuid,
        workspace_id -> Int4,
        #[max_length = 16]
        job_type -> Varchar,
        field -> Text,
        context -> Text,
        normalized_value -> Text,
        answer -> Jsonb,
        answered_by -> Nullable<Uuid>,
        job_id -> Nullable<Uuid>,
        updated_at -> Timestamptz,
        source_text -> Nullable<Text>,
        created -> Bool,
    }
}

diesel::table! {
    inbound_addresses (id) {
        id -> Int4,
        #[max_length = 64]
        token -> Varchar,
        channel_id -> Int4,
        #[max_length = 16]
        status -> Varchar,
        created_at -> Timestamptz,
        workspace_id -> Int4,
    }
}

diesel::table! {
    inbound_dead_letters (id) {
        id -> Int8,
        #[max_length = 320]
        envelope_recipient -> Varchar,
        #[max_length = 320]
        from_address -> Nullable<Varchar>,
        subject -> Nullable<Text>,
        s3_key -> Text,
        #[max_length = 32]
        reason -> Varchar,
        received_at -> Timestamptz,
    }
}

diesel::table! {
    instance_settings (id) {
        id -> Bool,
        license_key_encrypted -> Nullable<Bytea>,
        license_key_kek_id -> Nullable<Int2>,
        #[max_length = 16]
        license_source -> Nullable<Varchar>,
        license_installed_at -> Nullable<Timestamptz>,
        license_installed_by -> Nullable<Uuid>,
        license_last_refresh_at -> Nullable<Timestamptz>,
        license_last_refresh_error -> Nullable<Text>,
        #[max_length = 16]
        push_mode -> Nullable<Varchar>,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    knowledge_gap_signals (id) {
        id -> Int8,
        gap_id -> Int8,
        #[max_length = 32]
        signal_type -> Varchar,
        #[max_length = 32]
        source_kind -> Varchar,
        source_ref -> Text,
        payload -> Jsonb,
        confidence -> Int4,
        detected_by -> Nullable<Uuid>,
        detected_at -> Timestamptz,
        dismissed_at -> Nullable<Timestamptz>,
        dismissed_by -> Nullable<Uuid>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    knowledge_gaps (id) {
        id -> Int8,
        title -> Text,
        description -> Nullable<Text>,
        #[max_length = 32]
        status -> Varchar,
        assignee_uuid -> Nullable<Uuid>,
        resolved_page_id -> Nullable<Int4>,
        evidence_count -> Int4,
        last_evidence_at -> Nullable<Timestamptz>,
        impact_score -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        dismissed_at -> Nullable<Timestamptz>,
        dismissed_by -> Nullable<Uuid>,
        resolved_at -> Nullable<Timestamptz>,
        workspace_id -> Int4,
        draft_page_id -> Nullable<Int4>,
        subject_page_id -> Nullable<Int4>,
    }
}

diesel::table! {
    linked_tickets (ticket_id, linked_ticket_id) {
        ticket_id -> Int4,
        linked_ticket_id -> Int4,
        #[max_length = 50]
        relation_type -> Varchar,
        description -> Nullable<Text>,
        created_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    manufacturers (id) {
        id -> Int4,
        #[max_length = 255]
        name -> Varchar,
        workspace_id -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
    }
}

diesel::table! {
    notification_deliveries (notification_id, channel) {
        notification_id -> Int4,
        #[max_length = 16]
        channel -> Varchar,
        #[max_length = 16]
        status -> Varchar,
        attempts -> Int2,
        next_attempt_at -> Nullable<Timestamptz>,
        last_error -> Nullable<Text>,
        delivered_at -> Nullable<Timestamptz>,
        payload -> Jsonb,
        workspace_id -> Int4,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    notification_outbox (sync_id) {
        sync_id -> Int8,
        enqueued_at -> Timestamptz,
        attempts -> Int2,
        claimed_at -> Nullable<Timestamptz>,
        next_attempt_at -> Timestamptz,
        last_error -> Nullable<Text>,
        dead_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    notification_preferences (id) {
        id -> Int4,
        user_uuid -> Uuid,
        notification_type_id -> Int4,
        #[max_length = 20]
        channel -> Varchar,
        enabled -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        workspace_id -> Int4,
        frequency -> Nullable<Text>,
    }
}

diesel::table! {
    notification_rate_limits (id) {
        id -> Int4,
        user_uuid -> Uuid,
        notification_type_id -> Int4,
        #[max_length = 50]
        entity_type -> Varchar,
        entity_id -> Int4,
        last_notified_at -> Timestamptz,
    }
}

diesel::table! {
    notification_types (id) {
        id -> Int4,
        #[max_length = 50]
        code -> Varchar,
        #[max_length = 100]
        name -> Varchar,
        description -> Nullable<Text>,
        #[max_length = 50]
        category -> Varchar,
        default_channels -> Jsonb,
        created_at -> Timestamptz,
        interrupts -> Bool,
    }
}

diesel::table! {
    notifications (id) {
        id -> Int4,
        uuid -> Uuid,
        user_uuid -> Uuid,
        notification_type_id -> Int4,
        #[max_length = 50]
        entity_type -> Varchar,
        entity_id -> Int4,
        #[max_length = 255]
        title -> Varchar,
        body -> Nullable<Text>,
        metadata -> Nullable<Jsonb>,
        channels_delivered -> Jsonb,
        is_read -> Bool,
        read_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        workspace_id -> Int4,
        seen_at -> Nullable<Timestamptz>,
        archived_at -> Nullable<Timestamptz>,
        snoozed_until -> Nullable<Timestamptz>,
        interrupts -> Bool,
        source_sync_id -> Nullable<Int8>,
        actor_uuid -> Nullable<Uuid>,
    }
}

diesel::table! {
    outbound_emails (id) {
        id -> Int8,
        channel_id -> Nullable<Int4>,
        ticket_id -> Nullable<Int4>,
        comment_id -> Nullable<Int4>,
        recipient -> Text,
        subject -> Text,
        body_text -> Text,
        body_html -> Nullable<Text>,
        message_id -> Text,
        in_reply_to -> Nullable<Text>,
        references_list -> Array<Nullable<Text>>,
        headers_json -> Jsonb,
        status -> Text,
        attempts -> Int4,
        last_error -> Nullable<Text>,
        last_smtp_code -> Nullable<Int4>,
        next_attempt_at -> Timestamptz,
        lease_token -> Nullable<Uuid>,
        lease_expires_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        sent_at -> Nullable<Timestamptz>,
        failed_at -> Nullable<Timestamptz>,
        correlation_id -> Nullable<Uuid>,
        bounced_at -> Nullable<Timestamptz>,
        bounce_recipient -> Nullable<Text>,
        bounce_diagnostic -> Nullable<Text>,
        idempotency_key -> Nullable<Text>,
        workspace_id -> Int4,
        provider_message_id -> Nullable<Text>,
        #[max_length = 16]
        sender_identity -> Varchar,
        #[max_length = 16]
        mail_class -> Varchar,
        skip_if_seen_by -> Nullable<Uuid>,
        body_pruned_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    passkey_credentials (id) {
        id -> Uuid,
        user_uuid -> Uuid,
        credential_id -> Text,
        #[max_length = 100]
        name -> Varchar,
        credential -> Jsonb,
        transports -> Array<Nullable<Text>>,
        backup_eligible -> Bool,
        backup_state -> Bool,
        created_at -> Timestamptz,
        last_used_at -> Nullable<Timestamptz>,
        sign_count -> Int8,
        backup_state_changed_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    person_addresses (id) {
        id -> Int8,
        workspace_id -> Int4,
        holder -> Text,
        user_uuid -> Nullable<Uuid>,
        #[max_length = 320]
        email -> Varchar,
        email_key -> Text,
        kind -> Text,
        trust -> Text,
        is_mail_address -> Bool,
        added_by -> Nullable<Uuid>,
        source -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    person_holds (workspace_id, user_uuid) {
        workspace_id -> Int4,
        user_uuid -> Uuid,
        reason -> Text,
        placed_by -> Nullable<Uuid>,
        placed_at -> Timestamptz,
    }
}

diesel::table! {
    plugin_activity (id) {
        id -> Int4,
        uuid -> Uuid,
        plugin_id -> Int4,
        #[max_length = 100]
        action -> Varchar,
        details -> Nullable<Jsonb>,
        user_uuid -> Nullable<Uuid>,
        created_at -> Timestamptz,
        workspace_id -> Int4,
    }
}

diesel::table! {
    plugin_collection_rows (id) {
        id -> Int4,
        uuid -> Uuid,
        plugin_id -> Int4,
        schema_id -> Int4,
        data -> Jsonb,
        created_by -> Nullable<Uuid>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        workspace_id -> Int4,
    }
}

diesel::table! {
    plugin_collection_schemas (id) {
        id -> Int4,
        uuid -> Uuid,
        plugin_id -> Int4,
        #[max_length = 100]
        collection_name -> Varchar,
        schema -> Jsonb,
        version -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        workspace_id -> Int4,
    }
}

diesel::table! {
    plugin_data (id) {
        id -> Int4,
        uuid -> Uuid,
        plugin_id -> Int4,
        #[max_length = 20]
        data_type -> Varchar,
        #[max_length = 255]
        key -> Varchar,
        value -> Nullable<Jsonb>,
        is_secret -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        workspace_id -> Int4,
        version -> Int8,
    }
}

diesel::table! {
    plugin_local_signing_key (id) {
        id -> Int4,
        pubkey -> Text,
        encrypted_sk -> Bytea,
        #[max_length = 64]
        fingerprint -> Varchar,
        created_at -> Timestamptz,
        encrypted_sk_kek_id -> Int2,
    }
}

diesel::table! {
    plugin_registry_state (id) {
        id -> Int4,
        publishers_version -> Int8,
        index_version -> Int8,
        last_fetched_at -> Nullable<Timestamptz>,
        last_fetch_error -> Nullable<Text>,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    plugin_trusted_publishers (id) {
        id -> Int4,
        pubkey -> Text,
        #[max_length = 200]
        display_name -> Varchar,
        #[max_length = 32]
        tier -> Varchar,
        website -> Nullable<Text>,
        added_at -> Timestamptz,
        revoked_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    plugins (id) {
        id -> Int4,
        uuid -> Uuid,
        #[max_length = 100]
        name -> Varchar,
        #[max_length = 255]
        display_name -> Varchar,
        #[max_length = 50]
        version -> Varchar,
        description -> Nullable<Text>,
        manifest -> Jsonb,
        #[max_length = 50]
        trust_level -> Varchar,
        installed_by -> Nullable<Uuid>,
        installed_at -> Timestamptz,
        updated_at -> Timestamptz,
        #[max_length = 64]
        bundle_hash -> Nullable<Varchar>,
        bundle_size -> Nullable<Int4>,
        bundle_uploaded_at -> Nullable<Timestamptz>,
        #[max_length = 20]
        source -> Varchar,
        signer_pubkey -> Nullable<Text>,
        #[max_length = 32]
        signer_source -> Nullable<Varchar>,
        signature_metadata -> Nullable<Jsonb>,
        icon_svg -> Nullable<Bytea>,
        #[max_length = 32]
        state -> Varchar,
        bundle_js -> Nullable<Bytea>,
        workspace_id -> Int4,
        consented_permissions -> Nullable<Jsonb>,
        consented_at -> Nullable<Timestamptz>,
        consented_by -> Nullable<Uuid>,
    }
}

diesel::table! {
    project_tickets (project_id, ticket_id) {
        project_id -> Int4,
        ticket_id -> Int4,
        created_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        display_order -> Int4,
        workspace_id -> Int4,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use super::sql_types::ProjectStatus;

    projects (id) {
        id -> Int4,
        #[max_length = 255]
        name -> Varchar,
        description -> Nullable<Text>,
        status -> ProjectStatus,
        start_date -> Nullable<Date>,
        end_date -> Nullable<Date>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        owner_uuid -> Nullable<Uuid>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    refresh_tokens (id) {
        id -> Int4,
        #[max_length = 64]
        token_hash -> Varchar,
        user_uuid -> Uuid,
        created_at -> Timestamptz,
        expires_at -> Timestamptz,
        revoked_at -> Nullable<Timestamptz>,
        session_id -> Nullable<Uuid>,
        family_id -> Uuid,
        is_used -> Bool,
        used_at -> Nullable<Timestamptz>,
        #[max_length = 64]
        replaced_by_hash -> Nullable<Varchar>,
        grace_expires_at -> Nullable<Timestamptz>,
        #[max_length = 16]
        audience -> Varchar,
    }
}

diesel::table! {
    reset_tokens (token_hash) {
        #[max_length = 64]
        token_hash -> Varchar,
        user_uuid -> Uuid,
        #[max_length = 50]
        token_type -> Varchar,
        ip_address -> Nullable<Inet>,
        user_agent -> Nullable<Text>,
        created_at -> Timestamptz,
        expires_at -> Timestamptz,
        used_at -> Nullable<Timestamptz>,
        is_used -> Bool,
        metadata -> Nullable<Jsonb>,
    }
}

diesel::table! {
    retired_slugs (slug) {
        #[max_length = 64]
        slug -> Varchar,
        workspace_uuid -> Uuid,
        retired_at -> Timestamptz,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use super::sql_types::RuleApplicationStatus;

    rule_applications (id) {
        id -> Int8,
        workspace_id -> Int4,
        rule_id -> Int4,
        rule_version -> Int4,
        ticket_id -> Int4,
        status -> RuleApplicationStatus,
        correlation_id -> Nullable<Uuid>,
        actor_uuid -> Nullable<Uuid>,
        #[max_length = 16]
        actor_kind -> Varchar,
        originating_event_id -> Nullable<Uuid>,
        #[max_length = 64]
        originating_event_kind -> Nullable<Varchar>,
        condition_evaluation -> Nullable<Jsonb>,
        actions_taken -> Nullable<Jsonb>,
        actions_skipped -> Nullable<Jsonb>,
        failure_reason -> Nullable<Text>,
        applied_at -> Timestamptz,
    }
}

diesel::table! {
    rule_event_outbox (sync_id) {
        sync_id -> Int8,
        workspace_id -> Int4,
        enqueued_at -> Timestamptz,
        attempts -> Int2,
        claimed_at -> Nullable<Timestamptz>,
        next_attempt_at -> Timestamptz,
        last_error -> Nullable<Text>,
        dead_at -> Nullable<Timestamptz>,
        rerun -> Bool,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use super::sql_types::RuleTriggerKind;
    use super::sql_types::RuleState;

    rule_versions (id) {
        id -> Int4,
        rule_id -> Int4,
        workspace_id -> Int4,
        version -> Int4,
        #[max_length = 255]
        name -> Varchar,
        description -> Nullable<Text>,
        trigger_kind -> RuleTriggerKind,
        trigger_config -> Jsonb,
        conditions -> Jsonb,
        actions -> Jsonb,
        state -> RuleState,
        priority -> Int4,
        saved_by -> Nullable<Uuid>,
        saved_at -> Timestamptz,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use super::sql_types::RuleTriggerKind;
    use super::sql_types::RuleState;

    rules (id) {
        id -> Int4,
        workspace_id -> Int4,
        #[max_length = 255]
        name -> Varchar,
        description -> Nullable<Text>,
        trigger_kind -> RuleTriggerKind,
        trigger_config -> Jsonb,
        conditions -> Jsonb,
        actions -> Jsonb,
        reads_set -> Array<Nullable<Text>>,
        writes_set -> Array<Nullable<Text>>,
        state -> RuleState,
        priority -> Int4,
        last_fired_at -> Nullable<Timestamptz>,
        fire_count -> Int4,
        created_by -> Nullable<Uuid>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        archived_at -> Nullable<Timestamptz>,
        skipped_preflight_count -> Int8,
        skipped_condition_unmet_count -> Int8,
    }
}

diesel::table! {
    saved_views (id) {
        id -> Int4,
        uuid -> Uuid,
        #[max_length = 20]
        scope -> Varchar,
        scope_id -> Nullable<Text>,
        #[max_length = 120]
        name -> Varchar,
        shape -> Jsonb,
        filter -> Jsonb,
        created_by -> Uuid,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        #[max_length = 20]
        dataset -> Varchar,
        workspace_id -> Int4,
        #[max_length = 32]
        viz_type -> Varchar,
        viz_config -> Jsonb,
    }
}

diesel::table! {
    search_index_state (id) {
        id -> Int4,
        #[max_length = 50]
        entity_type -> Varchar,
        last_indexed_at -> Nullable<Timestamptz>,
        index_version -> Int4,
        document_count -> Int4,
        last_error -> Nullable<Text>,
        last_error_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    search_query_log (id) {
        id -> Int8,
        query_raw -> Text,
        query_norm -> Text,
        result_count -> Int4,
        searched_at -> Timestamptz,
        workspace_id -> Int4,
        user_uuid -> Nullable<Uuid>,
    }
}

diesel::table! {
    security_events (id) {
        id -> Int4,
        user_uuid -> Nullable<Uuid>,
        #[max_length = 50]
        event_type -> Varchar,
        ip_address -> Nullable<Inet>,
        user_agent -> Nullable<Text>,
        #[max_length = 255]
        location -> Nullable<Varchar>,
        details -> Nullable<Jsonb>,
        #[max_length = 20]
        severity -> Varchar,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    site_contacts (id) {
        id -> Int4,
        workspace_id -> Int4,
        site_id -> Int4,
        user_uuid -> Uuid,
        #[max_length = 32]
        role -> Nullable<Varchar>,
        priority -> Int2,
        created_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
    }
}

diesel::table! {
    site_locations (id) {
        id -> Int4,
        workspace_id -> Int4,
        site_id -> Int4,
        parent_id -> Nullable<Int4>,
        #[max_length = 120]
        name -> Varchar,
        #[max_length = 32]
        kind -> Nullable<Varchar>,
        depth -> Int2,
        sort_order -> Int4,
        latitude -> Nullable<Float8>,
        longitude -> Nullable<Float8>,
        notes -> Nullable<Text>,
        archived_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    site_settings (id) {
        id -> Int4,
        #[max_length = 255]
        app_name -> Varchar,
        #[max_length = 2048]
        logo_url -> Nullable<Varchar>,
        #[max_length = 2048]
        logo_light_url -> Nullable<Varchar>,
        #[max_length = 2048]
        favicon_url -> Nullable<Varchar>,
        #[max_length = 7]
        primary_color -> Nullable<Varchar>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        updated_by -> Nullable<Uuid>,
        guest_tickets_enabled -> Bool,
        guest_public_docs_enabled -> Bool,
        guest_kb_search_enabled -> Bool,
        guest_help_page_enabled -> Bool,
        #[max_length = 32]
        guest_ticket_default_priority -> Nullable<Varchar>,
        guest_ticket_rate_limit_per_hour -> Int4,
        guest_ticket_email_verification -> Bool,
        guest_ticket_attachments_enabled -> Bool,
        guest_ticket_intro_message -> Nullable<Text>,
        channel_auto_ack_enabled -> Bool,
        channel_auto_ack_template -> Nullable<Text>,
        feature_flags -> Jsonb,
        default_locale -> Text,
        default_timezone -> Text,
        workspace_id -> Int4,
        signature_default -> Nullable<Text>,
        email_security_note_enabled -> Bool,
        email_security_note_template -> Nullable<Text>,
        portal_share_by_domain -> Bool,
        approval_waiting_display -> Text,
        approval_skip_by -> Text,
        approval_auto_approve_days -> Nullable<Int4>,
        email_logo -> Nullable<Jsonb>,
        email_logo_light -> Nullable<Jsonb>,
        portal_share_staff_requests -> Bool,
        requester_asset_visibility -> Text,
        #[max_length = 3]
        currency_code -> Nullable<Bpchar>,
        requester_ack_enabled -> Bool,
        requester_ack_template -> Nullable<Text>,
        organisation_domains -> Array<Nullable<Text>>,
        erasure_requested_tickets -> Text,
        #[max_length = 2]
        country_code -> Nullable<Bpchar>,
        regional_confirmed_at -> Nullable<Timestamptz>,
        regional_confirmed_by -> Nullable<Uuid>,
        exchange_rates -> Nullable<Text>,
        workspace_setup_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    sites (id) {
        id -> Int4,
        workspace_id -> Int4,
        #[max_length = 200]
        name -> Varchar,
        #[max_length = 32]
        code -> Nullable<Varchar>,
        #[max_length = 32]
        kind -> Nullable<Varchar>,
        #[max_length = 16]
        status -> Varchar,
        #[max_length = 255]
        street -> Nullable<Varchar>,
        #[max_length = 128]
        city -> Nullable<Varchar>,
        #[max_length = 128]
        region -> Nullable<Varchar>,
        #[max_length = 32]
        postal_code -> Nullable<Varchar>,
        #[max_length = 128]
        country -> Nullable<Varchar>,
        latitude -> Nullable<Float8>,
        longitude -> Nullable<Float8>,
        #[max_length = 16]
        geocode_precision -> Nullable<Varchar>,
        #[max_length = 64]
        geocode_source -> Nullable<Varchar>,
        geocode_place_confirmed -> Nullable<Bool>,
        geocoded_at -> Nullable<Timestamptz>,
        #[max_length = 80]
        geocoded_hash -> Nullable<Varchar>,
        #[max_length = 80]
        address_hash -> Nullable<Varchar>,
        #[max_length = 64]
        time_zone -> Nullable<Varchar>,
        notes -> Nullable<Text>,
        residential -> Bool,
        origin_person_uuid -> Nullable<Uuid>,
        #[max_length = 255]
        external_ref -> Nullable<Varchar>,
        #[max_length = 16]
        source -> Varchar,
        import_job_id -> Nullable<Uuid>,
        created_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        updated_at -> Timestamptz,
        archived_at -> Nullable<Timestamptz>,
        address_changed_at -> Nullable<Timestamptz>,
        client_id -> Nullable<Int4>,
    }
}

diesel::table! {
    sla_policies (id) {
        id -> Int4,
        #[max_length = 120]
        name -> Varchar,
        target_response_minutes -> Nullable<Int4>,
        target_resolution_minutes -> Nullable<Int4>,
        working_calendar_id -> Nullable<Int4>,
        #[max_length = 20]
        priority_filter -> Nullable<Varchar>,
        category_id_filter -> Nullable<Int4>,
        is_default -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        workspace_id -> Int4,
        assignee_group_id_filter -> Nullable<Int4>,
        no_sla -> Bool,
        #[max_length = 16]
        clock_start -> Varchar,
    }
}

diesel::table! {
    support_access_log (id) {
        id -> Int8,
        workspace_id -> Int4,
        seq -> Int8,
        at -> Timestamptz,
        grant_id -> Uuid,
        session_id -> Nullable<Uuid>,
        #[max_length = 16]
        origin -> Varchar,
        cp_operator_id -> Uuid,
        #[max_length = 128]
        operator_label -> Varchar,
        #[max_length = 16]
        channel -> Varchar,
        #[max_length = 16]
        class -> Varchar,
        #[max_length = 64]
        tool -> Varchar,
        #[max_length = 32]
        target_kind -> Varchar,
        #[max_length = 128]
        target_id -> Nullable<Varchar>,
        page_size -> Nullable<Int4>,
        text_included -> Bool,
        #[max_length = 500]
        reason -> Varchar,
        cp_request_id -> Uuid,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use super::sql_types::SyncAggregate;
    use super::sql_types::SyncOp;

    sync_actions (sync_id, occurred_at) {
        sync_id -> Int8,
        event_uuid -> Uuid,
        aggregate -> SyncAggregate,
        aggregate_id -> Text,
        op -> SyncOp,
        #[max_length = 64]
        event_type -> Varchar,
        schema_version -> Int2,
        data -> Jsonb,
        groups -> Array<Nullable<Text>>,
        actor_uuid -> Nullable<Uuid>,
        #[max_length = 16]
        actor_kind -> Varchar,
        actor_ref -> Nullable<Text>,
        correlation_id -> Nullable<Uuid>,
        causation_id -> Nullable<Uuid>,
        client_tx_id -> Nullable<Text>,
        occurred_at -> Timestamptz,
        recorded_at -> Timestamptz,
        workspace_id -> Int4,
        xid8 -> Int8,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use super::sql_types::SyncAggregate;
    use super::sql_types::SyncOp;

    sync_actions_default (sync_id, occurred_at) {
        sync_id -> Int8,
        event_uuid -> Uuid,
        aggregate -> SyncAggregate,
        aggregate_id -> Text,
        op -> SyncOp,
        #[max_length = 64]
        event_type -> Varchar,
        schema_version -> Int2,
        data -> Jsonb,
        groups -> Array<Nullable<Text>>,
        actor_uuid -> Nullable<Uuid>,
        #[max_length = 16]
        actor_kind -> Varchar,
        actor_ref -> Nullable<Text>,
        correlation_id -> Nullable<Uuid>,
        causation_id -> Nullable<Uuid>,
        client_tx_id -> Nullable<Text>,
        occurred_at -> Timestamptz,
        recorded_at -> Timestamptz,
        workspace_id -> Int4,
        xid8 -> Int8,
    }
}

diesel::table! {
    sync_delta_tokens (id) {
        id -> Int4,
        #[max_length = 50]
        provider_type -> Varchar,
        #[max_length = 50]
        entity_type -> Varchar,
        delta_link -> Text,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        workspace_id -> Int4,
    }
}

diesel::table! {
    sync_history (id) {
        id -> Int4,
        #[max_length = 100]
        sync_type -> Varchar,
        #[max_length = 50]
        status -> Varchar,
        started_at -> Timestamptz,
        completed_at -> Nullable<Timestamptz>,
        error_message -> Nullable<Text>,
        records_processed -> Nullable<Int4>,
        records_created -> Nullable<Int4>,
        records_updated -> Nullable<Int4>,
        records_failed -> Nullable<Int4>,
        #[max_length = 255]
        tenant_id -> Nullable<Varchar>,
        initiated_by -> Nullable<Uuid>,
        is_delta -> Bool,
        workspace_id -> Int4,
    }
}

diesel::table! {
    system_meta (key) {
        key -> Text,
        value -> Jsonb,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    tags (id) {
        id -> Int4,
        #[max_length = 64]
        name -> Varchar,
        #[max_length = 32]
        color -> Nullable<Varchar>,
        description -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        archived_at -> Nullable<Timestamptz>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    ticket_approvals (id) {
        id -> Int4,
        ticket_id -> Int4,
        approver_uuid -> Uuid,
        decision -> Nullable<Text>,
        comment -> Nullable<Text>,
        channel -> Nullable<Text>,
        decided_by -> Nullable<Uuid>,
        decided_at -> Nullable<Timestamptz>,
        round -> Int4,
        workspace_id -> Int4,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    ticket_assets (ticket_id, asset_id) {
        ticket_id -> Int4,
        asset_id -> Int4,
        created_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    ticket_categories (id) {
        id -> Int4,
        uuid -> Uuid,
        #[max_length = 255]
        name -> Varchar,
        description -> Nullable<Text>,
        #[max_length = 7]
        color -> Nullable<Varchar>,
        #[max_length = 50]
        icon -> Nullable<Varchar>,
        display_order -> Int4,
        is_active -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        workspace_id -> Int4,
        requester_visible -> Bool,
        approval_required -> Bool,
        approval_rule -> Text,
        approval_by_manager -> Bool,
    }
}

diesel::table! {
    ticket_elapsed_queue (ticket_id, rule_id, clock_name) {
        workspace_id -> Int4,
        ticket_id -> Int4,
        rule_id -> Int4,
        clock_name -> Text,
        clock_started_at -> Timestamptz,
        due_at -> Timestamptz,
        claimed_at -> Nullable<Timestamptz>,
        attempts -> Int2,
    }
}

diesel::table! {
    ticket_merges (ticket_id) {
        ticket_id -> Int4,
        merged_into_ticket_id -> Int4,
        merged_at -> Timestamptz,
        merged_by_user_uuid -> Nullable<Uuid>,
        merge_reason -> Nullable<Text>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    ticket_places (ticket_id) {
        ticket_id -> Int4,
        workspace_id -> Int4,
        site_id -> Nullable<Int4>,
        location_id -> Nullable<Int4>,
        #[max_length = 255]
        label -> Nullable<Varchar>,
        #[max_length = 255]
        street -> Nullable<Varchar>,
        #[max_length = 128]
        city -> Nullable<Varchar>,
        #[max_length = 128]
        region -> Nullable<Varchar>,
        #[max_length = 32]
        postal_code -> Nullable<Varchar>,
        #[max_length = 128]
        country -> Nullable<Varchar>,
        latitude -> Nullable<Float8>,
        longitude -> Nullable<Float8>,
        #[max_length = 16]
        geocode_precision -> Nullable<Varchar>,
        #[max_length = 64]
        geocode_source -> Nullable<Varchar>,
        geocode_place_confirmed -> Nullable<Bool>,
        geocoded_at -> Nullable<Timestamptz>,
        #[max_length = 80]
        geocoded_hash -> Nullable<Varchar>,
        #[max_length = 80]
        address_hash -> Nullable<Varchar>,
        #[max_length = 16]
        origin -> Varchar,
        #[max_length = 16]
        origin_type -> Nullable<Varchar>,
        origin_person_uuid -> Nullable<Uuid>,
        residential -> Bool,
        created_by -> Nullable<Uuid>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        site_move_kept_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    ticket_ratings (ticket_id, rater_uuid) {
        ticket_id -> Int4,
        rater_uuid -> Uuid,
        rating -> Text,
        comment -> Nullable<Text>,
        workspace_id -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    ticket_rule_runs (root_id, ticket_id, rule_id) {
        root_id -> Uuid,
        ticket_id -> Int4,
        rule_id -> Int4,
        fired_at -> Timestamptz,
        workspace_id -> Int4,
        sync_id -> Int8,
        stopped -> Bool,
    }
}

diesel::table! {
    ticket_tags (ticket_id, tag_id) {
        ticket_id -> Int4,
        tag_id -> Int4,
        created_by -> Nullable<Uuid>,
        created_at -> Timestamptz,
        workspace_id -> Int4,
    }
}

diesel::table! {
    ticket_watchers (ticket_id, user_uuid) {
        ticket_id -> Int4,
        user_uuid -> Uuid,
        created_at -> Timestamptz,
        auto_added -> Bool,
        notify_on_internal_notes -> Bool,
        workspace_id -> Int4,
        added_by -> Nullable<Uuid>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use super::sql_types::TicketPriority;

    tickets (id) {
        id -> Int4,
        #[max_length = 255]
        title -> Varchar,
        priority -> TicketPriority,
        requester_uuid -> Nullable<Uuid>,
        assignee_uuid -> Nullable<Uuid>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        closed_at -> Nullable<Timestamptz>,
        closed_by -> Nullable<Uuid>,
        category_id -> Nullable<Int4>,
        #[max_length = 32]
        submitted_via -> Nullable<Varchar>,
        #[max_length = 32]
        verification_state -> Nullable<Varchar>,
        origin_channel_id -> Nullable<Int4>,
        workflow_state_id -> Int4,
        #[max_length = 20]
        triage_state -> Nullable<Varchar>,
        due_date -> Nullable<Timestamptz>,
        recurrence_rule -> Nullable<Text>,
        recurrence_template_id -> Nullable<Int4>,
        resolution_notes -> Nullable<Text>,
        workspace_id -> Int4,
        first_response_at -> Nullable<Timestamptz>,
        sla_response_target_at -> Nullable<Timestamptz>,
        sla_response_breached_at -> Nullable<Timestamptz>,
        sla_resolution_target_at -> Nullable<Timestamptz>,
        sla_resolution_breached_at -> Nullable<Timestamptz>,
        uuid -> Uuid,
        spam_suspected -> Bool,
        start_date -> Nullable<Timestamptz>,
        sla_clock_started_at -> Nullable<Timestamptz>,
        sla_paused_at -> Nullable<Timestamptz>,
        #[max_length = 16]
        sla_override -> Varchar,
        approval_state -> Nullable<Text>,
        number -> Int4,
        raised_by_staff -> Bool,
        blank_at -> Nullable<Timestamptz>,
        rules_held_at -> Nullable<Timestamptz>,
        rules_released_at -> Nullable<Timestamptz>,
        due_time -> Nullable<Time>,
        start_time -> Nullable<Time>,
        rank -> Nullable<Text>,
        estimate_minutes -> Nullable<Int4>,
        sla_timed_from -> Nullable<Timestamptz>,
        client_id -> Nullable<Int4>,
    }
}

diesel::table! {
    user_addresses (id) {
        id -> Int4,
        user_uuid -> Uuid,
        workspace_id -> Int4,
        #[max_length = 16]
        address_type -> Varchar,
        is_primary -> Bool,
        #[max_length = 255]
        street -> Nullable<Varchar>,
        #[max_length = 128]
        city -> Nullable<Varchar>,
        #[max_length = 128]
        region -> Nullable<Varchar>,
        #[max_length = 32]
        postal_code -> Nullable<Varchar>,
        #[max_length = 128]
        country -> Nullable<Varchar>,
        #[max_length = 32]
        source -> Nullable<Varchar>,
        #[max_length = 100]
        label -> Nullable<Varchar>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        latitude -> Nullable<Float8>,
        longitude -> Nullable<Float8>,
        #[max_length = 16]
        geocode_precision -> Nullable<Varchar>,
        #[max_length = 64]
        geocode_source -> Nullable<Varchar>,
        geocode_place_confirmed -> Nullable<Bool>,
        geocoded_at -> Nullable<Timestamptz>,
        #[max_length = 80]
        geocoded_hash -> Nullable<Varchar>,
        #[max_length = 80]
        address_hash -> Nullable<Varchar>,
    }
}

diesel::table! {
    user_auth_identities (id) {
        id -> Int4,
        user_uuid -> Uuid,
        provider_type -> Text,
        external_id -> Text,
        #[max_length = 320]
        email -> Nullable<Varchar>,
        metadata -> Nullable<Jsonb>,
        #[max_length = 255]
        password_hash -> Nullable<Varchar>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        workspace_id -> Nullable<Int4>,
    }
}

diesel::table! {
    user_emails (id) {
        id -> Int4,
        user_uuid -> Uuid,
        #[max_length = 320]
        email -> Varchar,
        #[max_length = 50]
        email_type -> Varchar,
        is_primary -> Bool,
        is_verified -> Bool,
        source -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        proven_at -> Nullable<Timestamptz>,
        standing -> Text,
        email_key -> Text,
    }
}

diesel::table! {
    user_field_schema (workspace_id) {
        workspace_id -> Int4,
        schema -> Jsonb,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        field_order -> Array<Nullable<Text>>,
    }
}

diesel::table! {
    user_groups (user_uuid, group_id) {
        user_uuid -> Uuid,
        group_id -> Int4,
        created_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    user_phone_numbers (id) {
        id -> Int4,
        user_uuid -> Uuid,
        workspace_id -> Int4,
        #[max_length = 64]
        phone -> Varchar,
        #[max_length = 16]
        phone_type -> Varchar,
        is_primary -> Bool,
        #[max_length = 32]
        source -> Nullable<Varchar>,
        #[max_length = 100]
        label -> Nullable<Varchar>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
    }
}

diesel::table! {
    user_preferences (user_uuid) {
        user_uuid -> Uuid,
        #[max_length = 50]
        theme -> Nullable<Varchar>,
        signature -> Nullable<Text>,
        dashboard_layout -> Nullable<Jsonb>,
        locale -> Nullable<Text>,
        timezone -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        interrupt_human_only -> Bool,
        #[max_length = 3]
        currency_code -> Nullable<Bpchar>,
        setup_flow_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    user_profiles (workspace_id, user_uuid) {
        user_uuid -> Uuid,
        workspace_id -> Int4,
        #[max_length = 255]
        job_title -> Nullable<Varchar>,
        #[max_length = 255]
        organization -> Nullable<Varchar>,
        #[max_length = 255]
        department -> Nullable<Varchar>,
        custom_fields -> Jsonb,
        directory_synced -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        #[max_length = 255]
        display_name -> Nullable<Varchar>,
        #[max_length = 2048]
        avatar_url -> Nullable<Varchar>,
        manager_uuid -> Nullable<Uuid>,
        site_id -> Nullable<Int4>,
        location_id -> Nullable<Int4>,
        client_id -> Nullable<Int4>,
        #[max_length = 16]
        client_source -> Nullable<Varchar>,
    }
}

diesel::table! {
    user_push_devices (id) {
        id -> Int4,
        user_uuid -> Uuid,
        workspace_id -> Int4,
        #[max_length = 16]
        platform -> Varchar,
        token -> Text,
        app_version -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        last_seen_at -> Timestamptz,
        revoked_at -> Nullable<Timestamptz>,
        session_id -> Uuid,
    }
}

diesel::table! {
    user_recovery_codes (id) {
        id -> Int8,
        user_uuid -> Uuid,
        code_hash -> Text,
        used_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    user_ticket_views (id) {
        id -> Int4,
        user_uuid -> Uuid,
        ticket_id -> Int4,
        first_viewed_at -> Timestamptz,
        last_viewed_at -> Timestamptz,
        view_count -> Int4,
        workspace_id -> Int4,
    }
}

diesel::table! {
    users (uuid) {
        uuid -> Uuid,
        #[max_length = 255]
        name -> Varchar,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        password_changed_at -> Nullable<Timestamptz>,
        #[max_length = 100]
        pronouns -> Nullable<Varchar>,
        #[max_length = 2048]
        avatar_url -> Nullable<Varchar>,
        #[max_length = 2048]
        banner_url -> Nullable<Varchar>,
        #[max_length = 2048]
        avatar_thumb -> Nullable<Varchar>,
        microsoft_uuid -> Nullable<Uuid>,
        mfa_enabled -> Bool,
        feature_flag_overrides -> Jsonb,
        deleted_at -> Nullable<Timestamptz>,
        mfa_secret -> Nullable<Bytea>,
        mfa_secret_kek_id -> Nullable<Int2>,
        #[max_length = 32]
        platform_role -> Varchar,
        #[max_length = 30]
        username -> Nullable<Varchar>,
        home_workspace_id -> Nullable<Int4>,
        claimed_at -> Nullable<Timestamptz>,
        claim_reason -> Nullable<Text>,
        absorbed_into -> Nullable<Uuid>,
        is_shared -> Bool,
        erased_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    webhook_deliveries (id) {
        id -> Int4,
        uuid -> Uuid,
        webhook_id -> Int4,
        #[max_length = 100]
        event_type -> Varchar,
        payload -> Jsonb,
        request_headers -> Nullable<Jsonb>,
        response_status -> Nullable<Int4>,
        response_body -> Nullable<Text>,
        response_headers -> Nullable<Jsonb>,
        attempt_number -> Int4,
        duration_ms -> Nullable<Int4>,
        error_message -> Nullable<Text>,
        delivered_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        next_retry_at -> Nullable<Timestamptz>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    webhook_outbox (sync_id) {
        sync_id -> Int8,
        enqueued_at -> Timestamptz,
    }
}

diesel::table! {
    webhooks (id) {
        id -> Int4,
        uuid -> Uuid,
        #[max_length = 255]
        name -> Varchar,
        url -> Text,
        #[max_length = 255]
        secret -> Varchar,
        events -> Array<Nullable<Text>>,
        enabled -> Bool,
        headers -> Nullable<Jsonb>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        last_triggered_at -> Nullable<Timestamptz>,
        failure_count -> Int4,
        disabled_reason -> Nullable<Text>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use super::sql_types::WorkflowStateCategory;

    workflow_states (id) {
        id -> Int4,
        #[max_length = 64]
        name -> Varchar,
        category -> WorkflowStateCategory,
        #[max_length = 20]
        color -> Varchar,
        position -> Int4,
        is_default -> Bool,
        archived_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        workspace_id -> Int4,
        pauses_sla -> Bool,
    }
}

diesel::table! {
    working_calendar_holidays (id) {
        id -> Int4,
        calendar_id -> Int4,
        date -> Date,
        #[max_length = 120]
        label -> Nullable<Varchar>,
        workspace_id -> Int4,
        #[max_length = 20]
        recurrence -> Varchar,
    }
}

diesel::table! {
    working_calendars (id) {
        id -> Int4,
        #[max_length = 120]
        name -> Varchar,
        #[max_length = 64]
        timezone -> Varchar,
        schedule -> Jsonb,
        is_default -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        created_by -> Nullable<Uuid>,
        workspace_id -> Int4,
    }
}

diesel::table! {
    workspace_email_settings (workspace_id) {
        workspace_id -> Int4,
        enabled -> Bool,
        #[max_length = 255]
        from_name -> Varchar,
        #[max_length = 320]
        from_email -> Varchar,
        #[max_length = 255]
        smtp_host -> Varchar,
        smtp_port -> Int4,
        #[max_length = 16]
        smtp_security -> Varchar,
        #[max_length = 255]
        smtp_username -> Varchar,
        encrypted_smtp_password -> Nullable<Bytea>,
        encrypted_kek_id -> Nullable<Int2>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        #[max_length = 16]
        sending_mode -> Varchar,
        #[max_length = 255]
        sending_domain -> Nullable<Varchar>,
        #[max_length = 63]
        dkim_selector -> Nullable<Varchar>,
        #[max_length = 16]
        dkim_algorithm -> Nullable<Varchar>,
        encrypted_dkim_private_key -> Nullable<Bytea>,
        dkim_kek_id -> Nullable<Int2>,
        #[max_length = 16]
        verification_status -> Varchar,
        verified_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    workspace_exchange_rates (workspace_id, base, quote) {
        workspace_id -> Int4,
        #[max_length = 3]
        base -> Bpchar,
        #[max_length = 3]
        quote -> Bpchar,
        rate -> Numeric,
        pair -> Text,
        updated_at -> Timestamptz,
        updated_by -> Nullable<Uuid>,
    }
}

diesel::table! {
    workspace_export_jobs (id) {
        id -> Uuid,
        workspace_id -> Int4,
        requested_by -> Nullable<Uuid>,
        #[max_length = 20]
        status -> Varchar,
        file_path -> Nullable<Text>,
        file_size -> Nullable<Int8>,
        error_message -> Nullable<Text>,
        created_at -> Timestamptz,
        completed_at -> Nullable<Timestamptz>,
        expires_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    workspace_features (workspace_id, feature) {
        workspace_id -> Int4,
        feature -> Text,
        state -> Text,
        updated_at -> Timestamptz,
        updated_by -> Nullable<Uuid>,
        on_since -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    workspace_file_purges (deleted_workspace_id) {
        deleted_workspace_id -> Int4,
        queued_at -> Timestamptz,
        attempts -> Int4,
        last_error -> Nullable<Text>,
        completed_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    workspace_identity_providers (id) {
        id -> Int4,
        kind -> Text,
        #[max_length = 80]
        display_name -> Varchar,
        issuer_url -> Text,
        client_id -> Text,
        encrypted_client_secret -> Nullable<Bytea>,
        encrypted_kek_id -> Nullable<Int2>,
        allowed_domains -> Array<Nullable<Text>>,
        enabled -> Bool,
        workspace_id -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        teams_enabled -> Bool,
        teams_app_id -> Uuid,
    }
}

diesel::table! {
    workspace_import_jobs (id) {
        id -> Uuid,
        workspace_id -> Int4,
        #[max_length = 16]
        runner -> Varchar,
        requested_by -> Nullable<Uuid>,
        #[max_length = 16]
        state -> Varchar,
        #[max_length = 16]
        stage -> Nullable<Varchar>,
        archive_key -> Nullable<Text>,
        archive_name -> Nullable<Text>,
        archive_size -> Int8,
        sealed -> Bool,
        regenerate_uuids -> Bool,
        report -> Nullable<Jsonb>,
        error -> Nullable<Jsonb>,
        created_people -> Array<Nullable<Uuid>>,
        files_restored -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        checked_at -> Nullable<Timestamptz>,
        confirmed_by -> Nullable<Uuid>,
        confirmed_at -> Nullable<Timestamptz>,
        applied_at -> Nullable<Timestamptz>,
        finished_at -> Nullable<Timestamptz>,
        reset_by -> Nullable<Uuid>,
        reset_at -> Nullable<Timestamptz>,
        pruned_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    workspace_ldap_settings (workspace_id) {
        workspace_id -> Int4,
        enabled -> Bool,
        #[max_length = 255]
        host -> Varchar,
        port -> Int4,
        #[max_length = 16]
        tls_mode -> Varchar,
        verify_certs -> Bool,
        ca_cert_pem -> Nullable<Text>,
        follow_referrals -> Bool,
        connect_timeout_secs -> Int4,
        #[max_length = 16]
        auth_mode -> Varchar,
        #[max_length = 512]
        bind_dn -> Varchar,
        encrypted_bind_password -> Nullable<Bytea>,
        encrypted_kek_id -> Nullable<Int2>,
        #[max_length = 512]
        user_base_dn -> Varchar,
        #[max_length = 64]
        username_attribute -> Varchar,
        user_filter -> Text,
        page_size -> Int4,
        attribute_map -> Jsonb,
        group_config -> Jsonb,
        provisioning -> Jsonb,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    workspace_ldap_sync_state (workspace_id) {
        workspace_id -> Int4,
        #[max_length = 16]
        mechanism -> Varchar,
        cookie -> Nullable<Bytea>,
        last_full_reconcile_at -> Nullable<Timestamptz>,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    workspace_members (workspace_id, user_uuid) {
        workspace_id -> Int4,
        user_uuid -> Uuid,
        #[max_length = 32]
        role -> Varchar,
        invited_at -> Timestamptz,
        accepted_at -> Nullable<Timestamptz>,
        removed_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    workspace_notices (id) {
        id -> Int4,
        #[max_length = 120]
        title -> Varchar,
        body -> Nullable<Text>,
        severity -> Text,
        starts_at -> Timestamptz,
        ends_at -> Timestamptz,
        incident_ticket_id -> Nullable<Int4>,
        created_by -> Nullable<Uuid>,
        workspace_id -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    workspace_notification_defaults (id) {
        id -> Int4,
        workspace_id -> Int4,
        notification_type_id -> Int4,
        #[max_length = 20]
        channel -> Varchar,
        frequency -> Text,
        locked -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    workspace_widget_settings (id) {
        id -> Int4,
        enabled -> Bool,
        allowed_origins -> Array<Nullable<Text>>,
        encrypted_secret -> Nullable<Bytea>,
        encrypted_kek_id -> Nullable<Int2>,
        workspace_id -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        encrypted_previous_secret -> Nullable<Bytea>,
        previous_kek_id -> Nullable<Int2>,
        previous_valid_until -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    workspaces (id) {
        id -> Int4,
        uuid -> Uuid,
        #[max_length = 64]
        slug -> Varchar,
        #[max_length = 200]
        name -> Varchar,
        #[max_length = 32]
        plan -> Varchar,
        settings -> Jsonb,
        created_at -> Timestamptz,
        archived_at -> Nullable<Timestamptz>,
        organisation_id -> Nullable<Int4>,
        custom_domain -> Nullable<Text>,
        seat_limit -> Nullable<Int4>,
        data_epoch -> Nullable<Uuid>,
        resync_floor -> Nullable<Int8>,
        billing_status -> Nullable<Text>,
        billing_trial_end -> Nullable<Timestamptz>,
        billing_cancel_at -> Nullable<Timestamptz>,
        billing_as_of -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    yjs_snapshots (id) {
        id -> Int8,
        workspace_id -> Int4,
        document_id -> Text,
        snapshot -> Bytea,
        state_vector -> Bytea,
        created_at -> Timestamptz,
    }
}

diesel::joinable!(absorb_pending -> workspaces (workspace_id));
diesel::joinable!(active_sessions -> users (user_uuid));
diesel::joinable!(active_sessions -> workspaces (workspace_id));
diesel::joinable!(api_tokens -> workspaces (workspace_id));
diesel::joinable!(article_content_revisions -> workspaces (workspace_id));
diesel::joinable!(article_contents -> workspaces (workspace_id));
diesel::joinable!(asset_audits -> users (recorded_by));
diesel::joinable!(asset_audits -> workspaces (workspace_id));
diesel::joinable!(asset_directory_memberships -> users (created_by));
diesel::joinable!(asset_directory_memberships -> workspaces (workspace_id));
diesel::joinable!(asset_disposals -> users (actor_uuid));
diesel::joinable!(asset_disposals -> workspaces (workspace_id));
diesel::joinable!(asset_group_assignments -> users (added_by));
diesel::joinable!(asset_group_assignments -> workspaces (workspace_id));
diesel::joinable!(asset_groups -> users (created_by));
diesel::joinable!(asset_groups -> workspaces (workspace_id));
diesel::joinable!(asset_kinds -> users (created_by));
diesel::joinable!(asset_kinds -> workspaces (workspace_id));
diesel::joinable!(asset_lifecycle_events -> users (actor_uuid));
diesel::joinable!(asset_lifecycle_events -> workspaces (workspace_id));
diesel::joinable!(asset_loans -> workspaces (workspace_id));
diesel::joinable!(asset_media -> users (uploaded_by));
diesel::joinable!(asset_media -> workspaces (workspace_id));
diesel::joinable!(asset_models -> users (created_by));
diesel::joinable!(asset_models -> workspaces (workspace_id));
diesel::joinable!(asset_moves -> users (recorded_by));
diesel::joinable!(asset_moves -> workspaces (workspace_id));
diesel::joinable!(asset_record_types -> users (created_by));
diesel::joinable!(asset_record_types -> workspaces (workspace_id));
diesel::joinable!(asset_records -> workspaces (workspace_id));
diesel::joinable!(asset_standins -> workspaces (workspace_id));
diesel::joinable!(asset_statuses -> users (created_by));
diesel::joinable!(asset_statuses -> workspaces (workspace_id));
diesel::joinable!(asset_usage_log -> users (recorded_by));
diesel::joinable!(asset_usage_log -> workspaces (workspace_id));
diesel::joinable!(assets -> workspaces (workspace_id));
diesel::joinable!(attachments -> users (uploaded_by));
diesel::joinable!(attachments -> workspaces (workspace_id));
diesel::joinable!(audit_log -> workspaces (workspace_id));
diesel::joinable!(audit_log_default -> workspaces (workspace_id));
diesel::joinable!(backup_jobs -> users (created_by));
diesel::joinable!(backup_jobs -> workspaces (workspace_id));
diesel::joinable!(bug_reports -> users (user_uuid));
diesel::joinable!(bug_reports -> workspaces (workspace_id));
diesel::joinable!(canned_response_insertions -> users (user_uuid));
diesel::joinable!(canned_response_insertions -> workspaces (workspace_id));
diesel::joinable!(canned_responses -> users (created_by));
diesel::joinable!(canned_responses -> workspaces (workspace_id));
diesel::joinable!(category_approvers -> users (user_uuid));
diesel::joinable!(category_approvers -> workspaces (workspace_id));
diesel::joinable!(category_group_visibility -> users (created_by));
diesel::joinable!(category_group_visibility -> workspaces (workspace_id));
diesel::joinable!(channel_credentials -> workspaces (workspace_id));
diesel::joinable!(channel_messages -> users (author_user_uuid));
diesel::joinable!(channel_messages -> workspaces (workspace_id));
diesel::joinable!(channels -> workspaces (workspace_id));
diesel::joinable!(client_domains -> users (created_by));
diesel::joinable!(client_domains -> workspaces (workspace_id));
diesel::joinable!(clients -> users (created_by));
diesel::joinable!(clients -> workspaces (workspace_id));
diesel::joinable!(comment_ticket_references -> workspaces (workspace_id));
diesel::joinable!(comments -> users (user_uuid));
diesel::joinable!(comments -> workspaces (workspace_id));
diesel::joinable!(credential_epochs -> users (user_uuid));
diesel::joinable!(csp_reports -> users (user_uuid));
diesel::joinable!(csp_reports -> workspaces (workspace_id));
diesel::joinable!(cycle_tickets -> users (added_by));
diesel::joinable!(cycle_tickets -> workspaces (workspace_id));
diesel::joinable!(cycles -> users (created_by));
diesel::joinable!(cycles -> workspaces (workspace_id));
diesel::joinable!(data_class_column_entries -> data_class_table_entries (table_name));
diesel::joinable!(documentation_collection_pages -> users (created_by));
diesel::joinable!(documentation_collection_pages -> workspaces (workspace_id));
diesel::joinable!(documentation_collection_visibility -> workspaces (workspace_id));
diesel::joinable!(documentation_collections -> users (created_by));
diesel::joinable!(documentation_collections -> workspaces (workspace_id));
diesel::joinable!(documentation_page_embeddings -> workspaces (workspace_id));
diesel::joinable!(documentation_page_tickets -> users (created_by));
diesel::joinable!(documentation_page_tickets -> workspaces (workspace_id));
diesel::joinable!(documentation_page_visibility -> workspaces (workspace_id));
diesel::joinable!(documentation_pages -> workspaces (workspace_id));
diesel::joinable!(documentation_revisions -> users (created_by));
diesel::joinable!(documentation_revisions -> workspaces (workspace_id));
diesel::joinable!(documentation_starred_pages -> users (user_uuid));
diesel::joinable!(documentation_starred_pages -> workspaces (workspace_id));
diesel::joinable!(documentation_subscriptions -> users (user_uuid));
diesel::joinable!(documentation_subscriptions -> workspaces (workspace_id));
diesel::joinable!(email_suppressions -> workspaces (workspace_id));
diesel::joinable!(erasure_ledger -> workspaces (workspace_id));
diesel::joinable!(group_includes -> users (created_by));
diesel::joinable!(group_includes -> workspaces (workspace_id));
diesel::joinable!(groups -> users (created_by));
diesel::joinable!(groups -> workspaces (workspace_id));
diesel::joinable!(import_jobs -> workspaces (workspace_id));
diesel::joinable!(import_source_ids -> workspaces (workspace_id));
diesel::joinable!(import_value_answers -> users (answered_by));
diesel::joinable!(import_value_answers -> workspaces (workspace_id));
diesel::joinable!(inbound_addresses -> workspaces (workspace_id));
diesel::joinable!(knowledge_gap_signals -> workspaces (workspace_id));
diesel::joinable!(knowledge_gaps -> workspaces (workspace_id));
diesel::joinable!(linked_tickets -> users (created_by));
diesel::joinable!(linked_tickets -> workspaces (workspace_id));
diesel::joinable!(manufacturers -> users (created_by));
diesel::joinable!(manufacturers -> workspaces (workspace_id));
diesel::joinable!(notification_deliveries -> workspaces (workspace_id));
diesel::joinable!(notification_preferences -> notification_types (notification_type_id));
diesel::joinable!(notification_preferences -> users (user_uuid));
diesel::joinable!(notification_preferences -> workspaces (workspace_id));
diesel::joinable!(notification_rate_limits -> notification_types (notification_type_id));
diesel::joinable!(notification_rate_limits -> users (user_uuid));
diesel::joinable!(notifications -> notification_types (notification_type_id));
diesel::joinable!(notifications -> workspaces (workspace_id));
diesel::joinable!(outbound_emails -> workspaces (workspace_id));
diesel::joinable!(passkey_credentials -> users (user_uuid));
diesel::joinable!(person_addresses -> workspaces (workspace_id));
diesel::joinable!(person_holds -> workspaces (workspace_id));
diesel::joinable!(plugin_activity -> users (user_uuid));
diesel::joinable!(plugin_activity -> workspaces (workspace_id));
diesel::joinable!(plugin_collection_rows -> users (created_by));
diesel::joinable!(plugin_collection_rows -> workspaces (workspace_id));
diesel::joinable!(plugin_collection_schemas -> workspaces (workspace_id));
diesel::joinable!(plugin_data -> workspaces (workspace_id));
diesel::joinable!(plugins -> workspaces (workspace_id));
diesel::joinable!(project_tickets -> users (created_by));
diesel::joinable!(project_tickets -> workspaces (workspace_id));
diesel::joinable!(projects -> workspaces (workspace_id));
diesel::joinable!(refresh_tokens -> users (user_uuid));
diesel::joinable!(reset_tokens -> users (user_uuid));
diesel::joinable!(rule_applications -> users (actor_uuid));
diesel::joinable!(rule_applications -> workspaces (workspace_id));
diesel::joinable!(rule_event_outbox -> workspaces (workspace_id));
diesel::joinable!(rule_versions -> users (saved_by));
diesel::joinable!(rule_versions -> workspaces (workspace_id));
diesel::joinable!(rules -> users (created_by));
diesel::joinable!(rules -> workspaces (workspace_id));
diesel::joinable!(saved_views -> users (created_by));
diesel::joinable!(saved_views -> workspaces (workspace_id));
diesel::joinable!(search_query_log -> users (user_uuid));
diesel::joinable!(search_query_log -> workspaces (workspace_id));
diesel::joinable!(security_events -> users (user_uuid));
diesel::joinable!(site_contacts -> workspaces (workspace_id));
diesel::joinable!(site_locations -> users (created_by));
diesel::joinable!(site_locations -> workspaces (workspace_id));
diesel::joinable!(site_settings -> workspaces (workspace_id));
diesel::joinable!(sites -> workspaces (workspace_id));
diesel::joinable!(sla_policies -> users (created_by));
diesel::joinable!(sla_policies -> workspaces (workspace_id));
diesel::joinable!(support_access_log -> workspaces (workspace_id));
diesel::joinable!(sync_actions -> workspaces (workspace_id));
diesel::joinable!(sync_actions_default -> workspaces (workspace_id));
diesel::joinable!(sync_delta_tokens -> workspaces (workspace_id));
diesel::joinable!(sync_history -> users (initiated_by));
diesel::joinable!(sync_history -> workspaces (workspace_id));
diesel::joinable!(tags -> workspaces (workspace_id));
diesel::joinable!(ticket_approvals -> workspaces (workspace_id));
diesel::joinable!(ticket_assets -> users (created_by));
diesel::joinable!(ticket_assets -> workspaces (workspace_id));
diesel::joinable!(ticket_categories -> users (created_by));
diesel::joinable!(ticket_categories -> workspaces (workspace_id));
diesel::joinable!(ticket_elapsed_queue -> workspaces (workspace_id));
diesel::joinable!(ticket_merges -> workspaces (workspace_id));
diesel::joinable!(ticket_places -> workspaces (workspace_id));
diesel::joinable!(ticket_ratings -> users (rater_uuid));
diesel::joinable!(ticket_ratings -> workspaces (workspace_id));
diesel::joinable!(ticket_rule_runs -> workspaces (workspace_id));
diesel::joinable!(ticket_tags -> users (created_by));
diesel::joinable!(ticket_tags -> workspaces (workspace_id));
diesel::joinable!(ticket_watchers -> users (user_uuid));
diesel::joinable!(ticket_watchers -> workspaces (workspace_id));
diesel::joinable!(tickets -> workspaces (workspace_id));
diesel::joinable!(user_addresses -> workspaces (workspace_id));
diesel::joinable!(user_auth_identities -> workspaces (workspace_id));
diesel::joinable!(user_field_schema -> users (created_by));
diesel::joinable!(user_field_schema -> workspaces (workspace_id));
diesel::joinable!(user_groups -> workspaces (workspace_id));
diesel::joinable!(user_phone_numbers -> workspaces (workspace_id));
diesel::joinable!(user_preferences -> users (user_uuid));
diesel::joinable!(user_profiles -> workspaces (workspace_id));
diesel::joinable!(user_push_devices -> users (user_uuid));
diesel::joinable!(user_push_devices -> workspaces (workspace_id));
diesel::joinable!(user_recovery_codes -> users (user_uuid));
diesel::joinable!(user_ticket_views -> users (user_uuid));
diesel::joinable!(user_ticket_views -> workspaces (workspace_id));
diesel::joinable!(users -> workspaces (home_workspace_id));
diesel::joinable!(webhook_deliveries -> workspaces (workspace_id));
diesel::joinable!(webhooks -> users (created_by));
diesel::joinable!(webhooks -> workspaces (workspace_id));
diesel::joinable!(workflow_states -> users (created_by));
diesel::joinable!(workflow_states -> workspaces (workspace_id));
diesel::joinable!(working_calendar_holidays -> workspaces (workspace_id));
diesel::joinable!(working_calendars -> users (created_by));
diesel::joinable!(working_calendars -> workspaces (workspace_id));
diesel::joinable!(workspace_email_settings -> workspaces (workspace_id));
diesel::joinable!(workspace_exchange_rates -> users (updated_by));
diesel::joinable!(workspace_exchange_rates -> workspaces (workspace_id));
diesel::joinable!(workspace_export_jobs -> workspaces (workspace_id));
diesel::joinable!(workspace_features -> users (updated_by));
diesel::joinable!(workspace_features -> workspaces (workspace_id));
diesel::joinable!(workspace_identity_providers -> workspaces (workspace_id));
diesel::joinable!(workspace_import_jobs -> workspaces (workspace_id));
diesel::joinable!(workspace_ldap_settings -> workspaces (workspace_id));
diesel::joinable!(workspace_ldap_sync_state -> workspaces (workspace_id));
diesel::joinable!(workspace_members -> users (user_uuid));
diesel::joinable!(workspace_members -> workspaces (workspace_id));
diesel::joinable!(workspace_notices -> users (created_by));
diesel::joinable!(workspace_notices -> workspaces (workspace_id));
diesel::joinable!(workspace_notification_defaults -> notification_types (notification_type_id));
diesel::joinable!(workspace_notification_defaults -> workspaces (workspace_id));
diesel::joinable!(workspace_widget_settings -> workspaces (workspace_id));
diesel::joinable!(yjs_snapshots -> workspaces (workspace_id));

diesel::allow_tables_to_appear_in_same_query!(
    absorb_pending,
    active_sessions,
    address_claim_log,
    address_migration_review,
    api_tokens,
    article_content_revisions,
    article_contents,
    asset_audits,
    asset_directory_memberships,
    asset_disposals,
    asset_group_assignments,
    asset_groups,
    asset_kinds,
    asset_lifecycle_events,
    asset_loans,
    asset_media,
    asset_models,
    asset_moves,
    asset_record_types,
    asset_records,
    asset_standins,
    asset_statuses,
    asset_usage_log,
    assets,
    attachments,
    audit_log,
    audit_log_default,
    backup_jobs,
    bug_reports,
    canned_response_insertions,
    canned_responses,
    category_approvers,
    category_group_visibility,
    channel_credentials,
    channel_messages,
    channels,
    client_domains,
    clients,
    comment_ticket_references,
    comments,
    credential_epochs,
    csp_reports,
    cycle_tickets,
    cycles,
    data_class_column_entries,
    data_class_table_entries,
    documentation_collection_pages,
    documentation_collection_visibility,
    documentation_collections,
    documentation_page_embeddings,
    documentation_page_tickets,
    documentation_page_visibility,
    documentation_pages,
    documentation_revisions,
    documentation_starred_pages,
    documentation_subscriptions,
    email_suppressions,
    erasure_ledger,
    exchange_rates,
    group_includes,
    groups,
    idempotency_keys,
    import_jobs,
    import_source_ids,
    import_value_answers,
    inbound_addresses,
    inbound_dead_letters,
    instance_settings,
    knowledge_gap_signals,
    knowledge_gaps,
    linked_tickets,
    manufacturers,
    notification_deliveries,
    notification_outbox,
    notification_preferences,
    notification_rate_limits,
    notification_types,
    notifications,
    outbound_emails,
    passkey_credentials,
    person_addresses,
    person_holds,
    plugin_activity,
    plugin_collection_rows,
    plugin_collection_schemas,
    plugin_data,
    plugin_local_signing_key,
    plugin_registry_state,
    plugin_trusted_publishers,
    plugins,
    project_tickets,
    projects,
    refresh_tokens,
    reset_tokens,
    retired_slugs,
    rule_applications,
    rule_event_outbox,
    rule_versions,
    rules,
    saved_views,
    search_index_state,
    search_query_log,
    security_events,
    site_contacts,
    site_locations,
    site_settings,
    sites,
    sla_policies,
    support_access_log,
    sync_actions,
    sync_actions_default,
    sync_delta_tokens,
    sync_history,
    system_meta,
    tags,
    ticket_approvals,
    ticket_assets,
    ticket_categories,
    ticket_elapsed_queue,
    ticket_merges,
    ticket_places,
    ticket_ratings,
    ticket_rule_runs,
    ticket_tags,
    ticket_watchers,
    tickets,
    user_addresses,
    user_auth_identities,
    user_emails,
    user_field_schema,
    user_groups,
    user_phone_numbers,
    user_preferences,
    user_profiles,
    user_push_devices,
    user_recovery_codes,
    user_ticket_views,
    users,
    webhook_deliveries,
    webhook_outbox,
    webhooks,
    workflow_states,
    working_calendar_holidays,
    working_calendars,
    workspace_email_settings,
    workspace_exchange_rates,
    workspace_export_jobs,
    workspace_features,
    workspace_file_purges,
    workspace_identity_providers,
    workspace_import_jobs,
    workspace_ldap_settings,
    workspace_ldap_sync_state,
    workspace_members,
    workspace_notices,
    workspace_notification_defaults,
    workspace_widget_settings,
    workspaces,
    yjs_snapshots,
);
