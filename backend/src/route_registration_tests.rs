//! Route-registration guard for the `main.rs` route decomposition.
//!
//! As domain routes move from the `main.rs` `App` builder into per-domain
//! `handlers::<domain>::config` functions, these probes assert every route each
//! `config` registers still resolves. A registered route returns 401/4xx/5xx
//! from its auth/DB extractors (or an app-data error), never 404 — so a 404
//! means a route was dropped or renamed during extraction. `{param}` segments
//! accept any value, so the probes use placeholders.
//!
//! These live centrally (rather than one per handler module) so the whole route
//! surface is verifiable in one place; they use the crate-internal
//! `test_helpers`, so they must be unit tests, not integration tests.

use crate::test_helpers::assert_config_registers;

#[actix_web::test]
async fn collab_images_config_routes_registered() {
    // Namespaced doc_id shape the editor builds: ws-{workspace_uuid}_doc-{page_uuid}.
    assert_config_registers(
        crate::handlers::collab_images::config,
        &[(
            "POST",
            "/documents/ws-3f8e9d4c-1234-5678-9abc-def012345678_doc-019eb4e2-dbaa-75e5-9eb2-aa3dc7d8a7cb/images",
        )],
    )
    .await;
}

#[actix_web::test]
async fn email_stop_config_routes_registered() {
    assert_config_registers(
        crate::handlers::email_stop::config,
        &[("GET", "/email/stop"), ("POST", "/email/stop")],
    )
    .await;
}

#[actix_web::test]
async fn location_config_routes_registered() {
    assert_config_registers(
        crate::handlers::location::config,
        &[("POST", "/location/search"), ("GET", "/location/backfill")],
    )
    .await;
}

#[actix_web::test]
async fn location_setup_config_routes_registered() {
    assert_config_registers(
        crate::handlers::location_setup::config,
        &[
            ("GET", "/location/credits"),
            ("GET", "/admin/places"),
            ("POST", "/admin/places/backfill/retry"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn sse_config_routes_registered() {
    assert_config_registers(crate::handlers::sse::config, &[("POST", "/events/token")]).await;
}

#[actix_web::test]
async fn workspace_data_export_config_routes_registered() {
    assert_config_registers(
        crate::handlers::workspace_data_export::config,
        &[
            ("POST", "/workspace/export"),
            ("GET", "/workspace/export"),
            ("GET", "/workspace/export/{id}"),
            ("GET", "/workspace/export/{id}/download"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn workspace_features_config_routes_registered() {
    assert_config_registers(
        crate::handlers::workspace_features::config,
        &[
            ("GET", "/workspace/features"),
            ("GET", "/admin/workspace/features"),
            ("PATCH", "/admin/workspace/features"),
        ],
    )
    .await;
}

/// The literal segments (`export`, `from-text`, `location-suggestions`) sit
/// beside `{id}` routes, so each is probed: `{id:\d+}` keeps them apart.
#[actix_web::test]
async fn places_config_routes_registered() {
    assert_config_registers(
        crate::handlers::places::config,
        &[
            ("GET", "/places/sites"),
            ("POST", "/places/sites"),
            ("GET", "/places/sites/export"),
            ("POST", "/places/sites/from-text"),
            ("GET", "/places/sites/1"),
            ("PATCH", "/places/sites/1"),
            ("POST", "/places/sites/1/from-text"),
            ("POST", "/places/sites/1/archive"),
            ("POST", "/places/sites/1/restore"),
            ("PUT", "/places/sites/1/pin"),
            ("DELETE", "/places/sites/1/pin"),
            ("GET", "/places/sites/1/locations"),
            ("POST", "/places/sites/1/locations"),
            ("POST", "/places/sites/1/locations/from-text"),
            ("GET", "/places/sites/1/contacts"),
            ("PUT", "/places/sites/1/contacts"),
            ("PATCH", "/places/locations/1"),
            ("DELETE", "/places/locations/1"),
            ("PUT", "/places/locations/1/pin"),
            ("GET", "/places/location-suggestions"),
            ("GET", "/places/pins"),
            ("GET", "/places/nearby"),
            ("GET", "/places/sites/1/brief"),
            ("GET", "/places/sites/1/timeline"),
            ("GET", "/places/locations/1/brief"),
            ("GET", "/places/locations/1/timeline"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn clients_config_routes_registered() {
    assert_config_registers(
        crate::handlers::clients::config,
        &[
            ("GET", "/clients"),
            ("POST", "/clients"),
            ("GET", "/clients/1"),
            ("PATCH", "/clients/1"),
            ("POST", "/clients/1/archive"),
            ("POST", "/clients/1/restore"),
            ("GET", "/clients/1/domains"),
            ("PUT", "/clients/1/domains"),
            ("GET", "/clients/1/brief"),
            ("PUT", "/users/019a0000-0000-7000-8000-00000000000a/client"),
            (
                "PUT",
                "/users/019a0000-0000-7000-8000-00000000000a/work-site",
            ),
            ("PUT", "/assets/1/client"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn ticket_places_config_routes_registered() {
    assert_config_registers(
        crate::handlers::ticket_places::config,
        &[
            ("GET", "/tickets/1/place"),
            ("PUT", "/tickets/1/place"),
            ("DELETE", "/tickets/1/place"),
            ("POST", "/tickets/1/place/refresh"),
            ("POST", "/tickets/1/place/keep"),
            ("GET", "/tickets/1/place/brief"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn workspace_import_config_routes_registered() {
    let job = "019a0000-0000-7000-8000-000000000000";
    assert_config_registers(
        crate::handlers::workspace_import::config,
        &[
            ("GET", "/workspace/imports".to_string()),
            ("POST", "/workspace/imports".to_string()),
            ("GET", "/workspace/imports/latest".to_string()),
            ("GET", format!("/workspace/imports/{job}")),
            ("POST", format!("/workspace/imports/{job}/check")),
            ("POST", format!("/workspace/imports/{job}/confirm")),
            ("POST", format!("/workspace/imports/{job}/reset")),
            ("POST", format!("/workspace/imports/{job}/retry-files")),
            ("POST", format!("/workspace/imports/{job}/invite")),
            ("GET", "/admin/workspaces/1/imports".to_string()),
            ("POST", "/admin/workspaces/1/imports".to_string()),
            ("GET", format!("/admin/workspaces/1/imports/{job}")),
            ("POST", format!("/admin/workspaces/1/imports/{job}/check")),
            ("POST", format!("/admin/workspaces/1/imports/{job}/confirm")),
            ("POST", format!("/admin/workspaces/1/imports/{job}/reset")),
            (
                "POST",
                format!("/admin/workspaces/1/imports/{job}/retry-files"),
            ),
        ]
        .iter()
        .map(|(m, p)| (*m, p.as_str()))
        .collect::<Vec<_>>(),
    )
    .await;
}

#[actix_web::test]
async fn approvals_routes_registered() {
    assert_config_registers(
        crate::handlers::approvals::config,
        &[
            ("GET", "/tickets/1/approval"),
            ("POST", "/tickets/1/approval/decide"),
            ("POST", "/tickets/1/approval/skip"),
        ],
    )
    .await;
    assert_config_registers(
        crate::handlers::approvals::portal_config,
        &[
            ("GET", "/approvals"),
            ("GET", "/approvals/1"),
            ("POST", "/approvals/1"),
        ],
    )
    .await;
    assert_config_registers(
        crate::handlers::approvals::portal_auth_config,
        &[("GET", "/approval")],
    )
    .await;
}

#[actix_web::test]
async fn widget_config_routes_registered() {
    assert_config_registers(
        crate::handlers::widget::config,
        &[
            ("GET", "/admin/widget"),
            ("PUT", "/admin/widget"),
            ("POST", "/admin/widget/secret"),
        ],
    )
    .await;
    assert_config_registers(
        crate::handlers::widget::portal_auth_config,
        &[("GET", "/widget")],
    )
    .await;
}

#[actix_web::test]
async fn teams_config_routes_registered() {
    assert_config_registers(
        crate::handlers::teams::config,
        &[
            ("GET", "/admin/teams"),
            ("PUT", "/admin/teams"),
            ("GET", "/admin/teams/package"),
        ],
    )
    .await;
    assert_config_registers(
        crate::handlers::teams::portal_auth_config,
        &[("POST", "/session")],
    )
    .await;
}

#[actix_web::test]
async fn approval_settings_config_routes_registered() {
    assert_config_registers(
        crate::handlers::approval_settings::config,
        &[
            ("GET", "/admin/approval-settings"),
            ("PUT", "/admin/approval-settings"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn asset_settings_config_routes_registered() {
    assert_config_registers(
        crate::handlers::asset_settings::config,
        &[
            ("GET", "/admin/asset-settings"),
            ("PUT", "/admin/asset-settings"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn regional_config_routes_registered() {
    assert_config_registers(
        crate::handlers::regional::config,
        &[("GET", "/admin/regional"), ("PATCH", "/admin/regional")],
    )
    .await;
}

#[actix_web::test]
async fn workspace_setup_config_routes_registered() {
    assert_config_registers(
        crate::handlers::workspace_setup::config,
        &[
            ("GET", "/admin/setup"),
            ("POST", "/admin/setup/workspace-done"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn exchange_rates_config_routes_registered() {
    assert_config_registers(
        crate::handlers::exchange_rates::config,
        &[
            ("GET", "/exchange-rates"),
            ("PUT", "/admin/exchange-rates"),
            ("PUT", "/admin/exchange-rates/manual/USD/AUD"),
            ("DELETE", "/admin/exchange-rates/manual/USD/AUD"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn requester_sso_config_routes_registered() {
    assert_config_registers(
        crate::handlers::requester_sso::config,
        &[
            ("GET", "/admin/requester-sso"),
            ("PUT", "/admin/requester-sso"),
            ("DELETE", "/admin/requester-sso"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn notices_config_routes_registered() {
    assert_config_registers(
        crate::handlers::notices::config,
        &[
            ("GET", "/notices"),
            ("POST", "/notices"),
            ("PUT", "/notices/1"),
            ("POST", "/notices/1/end"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn search_config_routes_registered() {
    assert_config_registers(
        crate::handlers::search::config,
        &[
            ("GET", "/search"),
            ("POST", "/search/rebuild"),
            ("GET", "/search/stats"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn notifications_config_routes_registered() {
    assert_config_registers(
        crate::handlers::notifications::config,
        &[
            ("GET", "/notifications"),
            ("GET", "/notifications/count"),
            ("GET", "/notifications/unseen-count"),
            ("POST", "/notifications/seen"),
            ("POST", "/notifications/unread"),
            ("POST", "/notifications/archive"),
            ("POST", "/notifications/unarchive"),
            ("POST", "/notifications/snooze"),
            ("POST", "/notifications/read"),
            ("POST", "/notifications/read-all"),
            ("GET", "/notifications/preferences"),
            ("PUT", "/notifications/preferences"),
            ("POST", "/notifications/delete"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn bug_reports_config_routes_registered() {
    assert_config_registers(
        crate::handlers::bug_reports::config,
        &[
            ("POST", "/bug-reports"),
            ("POST", "/feedback"),
            ("GET", "/feedback/mine"),
            ("GET", "/admin/bug-reports"),
            ("PUT", "/admin/bug-reports/1"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn tickets_config_routes_registered() {
    assert_config_registers(
        crate::handlers::tickets::config,
        &[
            ("GET", "/tickets"),
            ("GET", "/tickets/paginated"),
            ("GET", "/tickets/recent"),
            ("POST", "/tickets"),
            ("POST", "/tickets/empty"),
            ("POST", "/tickets/bulk"),
            ("POST", "/tickets/merge"),
            ("GET", "/tickets/1/merge-history"),
            ("GET", "/tickets/1/rule-applications"),
            ("GET", "/tickets/1/applicable-actions"),
            ("GET", "/tickets/1"),
            ("PUT", "/tickets/1"),
            ("PATCH", "/tickets/1"),
            ("DELETE", "/tickets/1"),
            ("POST", "/tickets/1/view"),
            ("DELETE", "/tickets/1/view"),
            ("GET", "/tickets/1/activity"),
            ("GET", "/tickets/1/loans"),
            ("POST", "/tickets/1/field-preview"),
            ("PUT", "/tickets/1/tags"),
            ("GET", "/tickets/1/watchers"),
            ("POST", "/tickets/1/watch"),
            ("DELETE", "/tickets/1/watch"),
            ("GET", "/tickets/1/watch/me"),
            ("PATCH", "/tickets/1/watch/preferences"),
            ("GET", "/tags"),
            ("POST", "/tags"),
            ("PATCH", "/tags/1"),
            ("DELETE", "/tags/1"),
            ("POST", "/import/json"),
            ("POST", "/tickets/1/link/1"),
            ("DELETE", "/tickets/1/unlink/1"),
            ("POST", "/tickets/1/assets/1"),
            ("DELETE", "/tickets/1/assets/1"),
            ("GET", "/tickets/1/asset-usage"),
            ("GET", "/tickets/1/comments"),
            ("POST", "/tickets/1/comments"),
            ("POST", "/tickets/1/notes/images"),
            ("DELETE", "/comments/1"),
            ("GET", "/comments/1/raw.eml"),
            ("GET", "/image-proxy/1/1"),
            ("DELETE", "/attachments/1"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn projects_config_routes_registered() {
    assert_config_registers(
        crate::handlers::projects::config,
        &[
            ("GET", "/projects"),
            ("POST", "/projects"),
            ("GET", "/projects/1"),
            ("PUT", "/projects/1"),
            ("DELETE", "/projects/1"),
            ("GET", "/projects/1/tickets"),
            ("GET", "/projects/1/dependencies"),
            ("POST", "/projects/1/tickets/new"),
            ("POST", "/projects/1/tickets/1"),
            ("DELETE", "/projects/1/tickets/1"),
            ("PUT", "/projects/1/tickets/order"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn groups_config_routes_registered() {
    assert_config_registers(
        crate::handlers::groups::config,
        &[
            ("GET", "/groups/details/1"),
            ("GET", "/groups"),
            ("POST", "/groups"),
            ("GET", "/groups/1"),
            ("PUT", "/groups/1"),
            ("DELETE", "/groups/1"),
            ("PUT", "/groups/1/members"),
            ("PUT", "/groups/1/assets"),
            ("GET", "/groups/1/includes"),
            ("PUT", "/groups/1/includes"),
            ("POST", "/groups/1/unmanage"),
            ("GET", "/users/1/groups"),
            ("PUT", "/users/1/groups"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn categories_config_routes_registered() {
    assert_config_registers(
        crate::handlers::categories::config,
        &[
            ("GET", "/categories"),
            ("GET", "/admin/categories"),
            ("POST", "/admin/categories"),
            ("PUT", "/admin/categories/reorder"),
            ("GET", "/admin/categories/1"),
            ("PUT", "/admin/categories/1"),
            ("DELETE", "/admin/categories/1"),
            ("PUT", "/admin/categories/1/visibility"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn api_tokens_config_routes_registered() {
    assert_config_registers(
        crate::handlers::api_tokens::config,
        &[
            ("GET", "/admin/api-tokens"),
            ("POST", "/admin/api-tokens"),
            ("GET", "/admin/api-tokens/1"),
            ("DELETE", "/admin/api-tokens/1"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn plugins_config_routes_registered() {
    assert_config_registers(
        crate::handlers::plugins::config,
        &[
            ("GET", "/admin/plugins"),
            ("GET", "/admin/plugins/config"),
            ("GET", "/admin/plugins/signing-overview"),
            ("POST", "/admin/plugins/install"),
            ("GET", "/admin/plugins/registry"),
            ("POST", "/admin/plugins/registry/refresh"),
            ("POST", "/admin/plugins/registry/install"),
            ("GET", "/admin/plugins/1"),
            ("PUT", "/admin/plugins/1"),
            ("DELETE", "/admin/plugins/1"),
            ("GET", "/admin/plugins/1/settings"),
            ("POST", "/admin/plugins/1/settings"),
            ("DELETE", "/admin/plugins/1/settings/1"),
            ("GET", "/admin/plugins/1/activity"),
            ("GET", "/plugins/enabled"),
            ("GET", "/plugins/1/bundle"),
            ("GET", "/plugins/1/icon"),
            ("GET", "/plugins/1/storage/1"),
            ("POST", "/plugins/1/storage"),
            ("DELETE", "/plugins/1/storage/1"),
            ("POST", "/plugins/1/proxy"),
            ("POST", "/plugins/1/events"),
            ("GET", "/plugins/1/collections"),
            ("GET", "/plugins/1/collections/1"),
            ("GET", "/plugins/1/collections/1/rows"),
            ("POST", "/plugins/1/collections/1/rows"),
            ("GET", "/plugins/1/collections/1/rows/1"),
            ("PUT", "/plugins/1/collections/1/rows/1"),
            ("DELETE", "/plugins/1/collections/1/rows/1"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn users_config_routes_registered() {
    assert_config_registers(
        crate::handlers::users::config,
        &[
            ("GET", "/users"),
            ("GET", "/users/paginated"),
            ("POST", "/users/batch"),
            ("POST", "/users/bulk"),
            ("POST", "/users/cleanup-images"),
            ("POST", "/users/regenerate-thumbnails"),
            ("GET", "/users/auth-identities"),
            ("DELETE", "/users/auth-identities/1"),
            ("POST", "/users"),
            ("GET", "/users/1"),
            ("PUT", "/users/1"),
            ("DELETE", "/users/1"),
            ("POST", "/users/1/restore"),
            ("DELETE", "/users/1/purge"),
            ("POST", "/users/1/image"),
            ("GET", "/users/1/emails"),
            ("POST", "/users/1/emails"),
            ("PUT", "/users/1/emails/1"),
            ("DELETE", "/users/1/emails/1"),
            ("GET", "/users/1/profile-fields"),
            ("PUT", "/users/1/profile-fields"),
            ("GET", "/users/1/phones"),
            ("POST", "/users/1/phones"),
            ("PUT", "/users/1/phones/1"),
            ("DELETE", "/users/1/phones/1"),
            ("GET", "/users/1/addresses"),
            ("POST", "/users/1/addresses"),
            ("PUT", "/users/1/addresses/1"),
            ("DELETE", "/users/1/addresses/1"),
            ("PUT", "/users/1/addresses/1/pin"),
            ("DELETE", "/users/1/addresses/1/pin"),
            ("GET", "/admin/user-fields"),
            ("PUT", "/admin/user-fields"),
            ("GET", "/ldap/settings"),
            ("GET", "/ldap/sync-history"),
            ("PUT", "/ldap/settings"),
            ("GET", "/ldap/presets"),
            ("POST", "/ldap/test-connection"),
            ("GET", "/ldap/discover-groups"),
            ("POST", "/ldap/preview"),
            ("POST", "/ldap/sync"),
            ("GET", "/users/1/with-emails"),
            ("GET", "/users/1/profile"),
            ("GET", "/users/1/auth-identities"),
            ("DELETE", "/users/1/auth-identities/1"),
            ("POST", "/users/1/resend-invitation"),
            ("GET", "/users/1/security-info"),
            ("POST", "/users/1/reset-password"),
            ("POST", "/users/1/disable-mfa"),
            ("DELETE", "/users/1/passkeys/1"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn assets_config_routes_registered() {
    assert_config_registers(
        crate::handlers::assets::config,
        &[
            ("GET", "/assets"),
            ("GET", "/assets/paginated"),
            ("GET", "/assets/paginated/excluding"),
            ("POST", "/assets/bulk"),
            ("GET", "/assets/calendar-overlay"),
            ("GET", "/assets/export"),
            ("GET", "/assets/locations"),
            ("GET", "/assets/itad-vendors"),
            ("GET", "/assets/statuses"),
            ("GET", "/assets/record-types"),
            ("GET", "/assets/record-types/catalogue"),
            ("POST", "/assets/record-types/catalogue/repair"),
            ("GET", "/assets/record-vendors"),
            ("GET", "/assets/records"),
            ("GET", "/assets/records/facets"),
            ("GET", "/assets/records/export"),
            // Literal beside `/assets/{id}`, which `{id:\d+}` keeps apart.
            ("POST", "/assets/moves"),
            ("GET", "/assets/standins"),
            ("POST", "/assets/standins/1/end"),
            ("GET", "/assets/grouping-dataset"),
            ("POST", "/assets/rollouts"),
            ("GET", "/asset-kinds"),
            ("GET", "/manufacturers"),
            ("POST", "/manufacturers"),
            ("GET", "/manufacturers/1"),
            ("PUT", "/manufacturers/1"),
            ("DELETE", "/manufacturers/1"),
            ("GET", "/asset-models"),
            ("POST", "/asset-models"),
            ("GET", "/asset-models/1"),
            ("PUT", "/asset-models/1"),
            ("DELETE", "/asset-models/1"),
            ("GET", "/asset-groups"),
            ("POST", "/asset-groups"),
            ("PUT", "/asset-groups/1"),
            ("POST", "/asset-groups/1/archive"),
            ("POST", "/asset-groups/1/restore"),
            ("POST", "/assets"),
            ("POST", "/assets/empty"),
            ("POST", "/assets/1/model"),
            ("DELETE", "/assets/1/model"),
            ("GET", "/assets/1"),
            ("PUT", "/assets/1"),
            ("DELETE", "/assets/1"),
            ("POST", "/assets/1/unmanage"),
            ("GET", "/assets/1/lifecycle"),
            ("POST", "/assets/1/lifecycle"),
            ("GET", "/assets/1/disposal"),
            ("GET", "/assets/1/record-card"),
            ("GET", "/assets/1/loans"),
            ("POST", "/assets/1/loans"),
            ("PATCH", "/assets/1/loans/1"),
            ("POST", "/assets/1/loans/1/return"),
            ("GET", "/assets/1/records"),
            ("POST", "/assets/1/records"),
            ("GET", "/assets/1/records/summary"),
            ("GET", "/assets/1/records/1"),
            ("PATCH", "/assets/1/records/1"),
            ("DELETE", "/assets/1/records/1"),
            ("PUT", "/assets/1/records/1/media"),
            ("POST", "/assets/1/records/1/replacement"),
            ("GET", "/assets/1/place"),
            ("GET", "/assets/1/moves"),
            ("POST", "/assets/1/moves"),
            ("POST", "/assets/1/standins"),
            ("GET", "/assets/1/timeline"),
            ("GET", "/assets/1/media"),
            ("POST", "/assets/1/media"),
            ("PUT", "/assets/1/media/1"),
            ("DELETE", "/assets/1/media/1"),
            ("POST", "/assets/1/usage"),
            ("GET", "/assets/1/usage"),
            ("POST", "/assets/1/audit"),
            ("GET", "/assets/1/audits"),
            ("PUT", "/assets/1/groups"),
            ("GET", "/users/1/assets"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn documentation_config_routes_registered() {
    assert_config_registers(
        crate::handlers::documentation::config,
        &[
            ("GET", "/documentation/pages"),
            ("POST", "/documentation/pages"),
            ("GET", "/documentation/pages/export"),
            ("GET", "/documentation/export.zip"),
            ("GET", "/documentation/pages/top-level"),
            ("GET", "/documentation/pages/uncollected"),
            ("POST", "/documentation/pages/reorder"),
            ("POST", "/documentation/pages/move"),
            ("GET", "/documentation/pages/ordered/top-level"),
            ("GET", "/documentation/pages/ordered/parent/1"),
            ("GET", "/documentation/pages/parent/1"),
            ("GET", "/documentation/pages/uuid/1/content"),
            ("GET", "/documentation/pages/slug/1"),
            ("GET", "/documentation/pages/slug/1/with-children"),
            ("GET", "/documentation/pages/archived"),
            ("GET", "/documentation/pages/trash"),
            ("GET", "/documentation/starred"),
            ("GET", "/documentation/pages/1"),
            ("PUT", "/documentation/pages/1"),
            ("DELETE", "/documentation/pages/1"),
            ("GET", "/documentation/pages/1/with-children-by-parent"),
            ("GET", "/documentation/pages/1/with-ordered-children"),
            ("PUT", "/documentation/pages/1/embeddings"),
            ("GET", "/documentation/pages/1/export/markdown"),
            ("GET", "/documentation/pages/1/collections"),
            ("PUT", "/documentation/pages/1/collections"),
            ("GET", "/documentation/pages/1/visibility"),
            ("PUT", "/documentation/pages/1/visibility"),
            ("GET", "/documentation/pages/1/subscription"),
            ("POST", "/documentation/pages/1/subscribe"),
            ("DELETE", "/documentation/pages/1/subscribe"),
            ("GET", "/documentation/pages/1/starred"),
            ("POST", "/documentation/pages/1/star"),
            ("DELETE", "/documentation/pages/1/star"),
            ("POST", "/documentation/pages/1/restore"),
            ("DELETE", "/documentation/pages/1/permanent"),
            ("GET", "/tickets/1/documentation"),
            ("POST", "/tickets/1/documentation/create"),
            ("POST", "/tickets/1/flag-as-gap"),
            ("DELETE", "/tickets/1/flag-as-gap"),
            ("GET", "/knowledge-gaps"),
            ("POST", "/knowledge-gaps/detect-clusters"),
            ("POST", "/knowledge-gaps/detect-failed-searches"),
            ("POST", "/knowledge-gaps/detect-stale-docs"),
            ("POST", "/knowledge-gaps/dismiss"),
            ("POST", "/knowledge-gaps/reopen"),
            ("GET", "/knowledge-gaps/1"),
            ("POST", "/knowledge-gaps/1/dismiss"),
            ("POST", "/knowledge-gaps/1/resolve"),
            ("GET", "/tickets/1/documentation-pages"),
            ("GET", "/documentation/pages/1/tickets"),
            ("POST", "/documentation/pages/1/tickets"),
            ("DELETE", "/documentation/pages/1/tickets/1"),
            ("POST", "/documentation/pages/1/verification"),
            ("DELETE", "/documentation/pages/1/verification"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn documentation_collections_config_routes_registered() {
    assert_config_registers(
        crate::handlers::documentation_collections::config,
        &[
            ("GET", "/documentation/collections"),
            ("POST", "/documentation/collections"),
            ("POST", "/documentation/collections/reorder"),
            ("GET", "/documentation/collections/slug/1"),
            ("GET", "/documentation/collections/1"),
            ("PUT", "/documentation/collections/1"),
            ("DELETE", "/documentation/collections/1"),
            ("POST", "/documentation/collections/1/pages"),
            ("DELETE", "/documentation/collections/1/pages/1"),
            ("GET", "/documentation/collections/1/visibility"),
            ("PUT", "/documentation/collections/1/visibility"),
            ("GET", "/documentation/collections/1/page-overrides"),
            ("PUT", "/documentation/1"),
            ("DELETE", "/documentation/1"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn auth_providers_config_routes_registered() {
    assert_config_registers(
        crate::handlers::auth_providers::config,
        &[("GET", "/admin/auth/providers")],
    )
    .await;
}

#[actix_web::test]
async fn email_config_routes_registered() {
    assert_config_registers(
        crate::handlers::email::config,
        &[
            ("GET", "/admin/email/config"),
            ("GET", "/admin/email/outbound"),
            ("DELETE", "/admin/email/outbound"),
            ("PUT", "/admin/email/outbound/mode"),
            ("PUT", "/admin/email/outbound/domain"),
            ("POST", "/admin/email/outbound/verify"),
            ("GET", "/admin/email/outbound/dns-check"),
            ("POST", "/admin/email/outbound/test"),
            ("GET", "/admin/email/outbound/domain-connect"),
            ("POST", "/admin/email/outbound/domain-connect"),
            ("POST", "/admin/email/outbound/domain-connect/return"),
            ("PUT", "/admin/email/outbound/relay"),
            ("DELETE", "/admin/email/outbound/relay/password"),
            ("POST", "/admin/email/outbound/relay/test"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn system_config_routes_registered() {
    assert_config_registers(
        crate::handlers::system::config,
        &[
            ("GET", "/admin/system/info"),
            ("GET", "/admin/system/updates"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn admin_workspaces_config_routes_registered() {
    assert_config_registers(
        crate::handlers::admin_workspaces::config,
        &[
            ("GET", "/admin/workspaces"),
            ("POST", "/admin/workspaces"),
            ("GET", "/admin/edition"),
            ("PATCH", "/admin/workspaces/1"),
            ("DELETE", "/admin/workspaces/1"),
            ("POST", "/admin/workspaces/1/archive"),
            ("POST", "/admin/workspaces/1/restore"),
            ("GET", "/admin/workspaces/1/members"),
            ("POST", "/admin/workspaces/1/members"),
            ("PATCH", "/admin/workspaces/1/members/1"),
            ("DELETE", "/admin/workspaces/1/members/1"),
            ("GET", "/me/workspaces"),
            ("GET", "/workspace/members"),
            ("PATCH", "/workspace/members/1"),
            ("DELETE", "/workspace/members/1"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn admin_license_config_routes_registered() {
    assert_config_registers(
        crate::handlers::admin_license::config,
        &[
            ("GET", "/admin/license"),
            ("PUT", "/admin/license"),
            ("DELETE", "/admin/license"),
            ("POST", "/admin/license/link"),
            ("GET", "/admin/license/link"),
            ("DELETE", "/admin/license/link"),
            ("POST", "/admin/license/refresh"),
            ("PUT", "/admin/push-mode"),
            ("POST", "/admin/push-mode/retry"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn guest_settings_config_routes_registered() {
    assert_config_registers(
        crate::handlers::guest_settings::config,
        &[
            ("GET", "/admin/guest-settings"),
            ("PATCH", "/admin/guest-settings"),
            ("GET", "/workspace/portal"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn channels_config_routes_registered() {
    assert_config_registers(
        crate::handlers::channels::config,
        &[
            ("GET", "/admin/channels"),
            ("POST", "/admin/channels"),
            ("GET", "/admin/channels/1"),
            ("PATCH", "/admin/channels/1"),
            ("DELETE", "/admin/channels/1"),
            ("DELETE", "/admin/channels/1/credentials"),
            ("POST", "/admin/channels/email/test"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn scheduler_config_routes_registered() {
    assert_config_registers(
        crate::handlers::scheduler::config,
        &[("GET", "/admin/scheduler/status")],
    )
    .await;
}

#[actix_web::test]
async fn csp_reports_config_routes_registered() {
    assert_config_registers(
        crate::handlers::csp_reports::config,
        &[("GET", "/admin/csp-reports")],
    )
    .await;
}

#[actix_web::test]
async fn audit_config_routes_registered() {
    assert_config_registers(
        crate::handlers::audit::config,
        &[("GET", "/admin/audit-log"), ("GET", "/admin/audit")],
    )
    .await;
}

#[actix_web::test]
async fn email_queue_config_routes_registered() {
    assert_config_registers(
        crate::handlers::email_queue::config,
        &[
            ("GET", "/admin/email-queue"),
            ("GET", "/admin/email-queue/stats"),
            ("GET", "/admin/inbound/dead-letters"),
            ("POST", "/admin/email-queue/1/retry"),
            ("POST", "/admin/email-queue/1/cancel"),
            ("GET", "/admin/email-suppressions"),
            ("POST", "/admin/email-suppressions"),
            ("DELETE", "/admin/email-suppressions/1"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn analytics_config_routes_registered() {
    assert_config_registers(
        crate::handlers::analytics::config,
        &[("GET", "/dashboard/stats"), ("GET", "/dashboard/kpi")],
    )
    .await;
}

#[actix_web::test]
async fn canned_responses_config_routes_registered() {
    assert_config_registers(
        crate::handlers::canned_responses::config,
        &[
            ("GET", "/canned-responses"),
            ("POST", "/canned-responses/1/insertions"),
            ("POST", "/admin/canned-responses"),
            ("GET", "/admin/canned-response-starters"),
            ("PATCH", "/admin/canned-responses/1"),
            ("DELETE", "/admin/canned-responses/1"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn rules_config_routes_registered() {
    assert_config_registers(
        crate::handlers::rules::config,
        &[
            ("GET", "/admin/rule-starters"),
            ("GET", "/rules"),
            ("POST", "/rules"),
            ("POST", "/rules/preview"),
            ("GET", "/rules/conflicts"),
            ("POST", "/rules/1/apply"),
            ("PATCH", "/rules/1/state"),
            ("POST", "/rules/1/restore"),
            ("GET", "/rules/1/versions"),
            ("GET", "/rules/1/versions/1"),
            ("GET", "/rules/1"),
            ("PUT", "/rules/1"),
            ("DELETE", "/rules/1"),
            ("GET", "/rule-applications"),
            ("GET", "/rule-applications/1"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn saved_views_config_routes_registered() {
    assert_config_registers(
        crate::handlers::saved_views::config,
        &[
            ("GET", "/saved-views"),
            ("POST", "/saved-views"),
            ("GET", "/saved-views/1"),
            ("PATCH", "/saved-views/1"),
            ("DELETE", "/saved-views/1"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn cycles_config_routes_registered() {
    assert_config_registers(
        crate::handlers::cycles::config,
        &[
            ("GET", "/cycles"),
            ("GET", "/projects/1/cycles"),
            ("POST", "/projects/1/cycles"),
            ("GET", "/cycles/1"),
            ("PATCH", "/cycles/1"),
            ("DELETE", "/cycles/1"),
            ("POST", "/cycles/1/complete"),
            ("GET", "/cycles/1/stats"),
            ("GET", "/cycles/1/burnup"),
            ("GET", "/cycles/1/tickets"),
            ("POST", "/cycles/1/tickets/1"),
            ("DELETE", "/cycles/1/tickets/1"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn sla_config_routes_registered() {
    assert_config_registers(
        crate::handlers::sla::config,
        &[
            ("GET", "/admin/sla/policies"),
            ("POST", "/admin/sla/policies"),
            ("GET", "/admin/sla/policies/matches"),
            ("PATCH", "/admin/sla/policies/1"),
            ("DELETE", "/admin/sla/policies/1"),
            ("GET", "/admin/sla/calendars"),
            ("POST", "/admin/sla/calendars"),
            ("PATCH", "/admin/sla/calendars/1"),
            ("DELETE", "/admin/sla/calendars/1"),
            ("GET", "/admin/sla/calendars/1/holidays"),
            ("POST", "/admin/sla/calendars/1/holidays"),
            ("DELETE", "/admin/sla/holidays/1"),
            ("GET", "/tickets/1/sla/explain"),
            ("GET", "/sla/workspace-summary"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn workflow_states_config_routes_registered() {
    assert_config_registers(
        crate::handlers::workflow_states::config,
        &[
            ("GET", "/workflow-states"),
            ("POST", "/admin/workflow-states"),
            ("PATCH", "/admin/workflow-states/1"),
            ("DELETE", "/admin/workflow-states/1"),
            ("GET", "/admin/workflow-states/archived"),
            ("POST", "/admin/workflow-states/1/restore"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn asset_kinds_config_routes_registered() {
    assert_config_registers(
        crate::handlers::asset_kinds::config,
        &[
            ("GET", "/admin/asset-kinds/1"),
            ("POST", "/admin/asset-kinds"),
            ("GET", "/admin/asset-kinds/1/usage"),
            ("PUT", "/admin/asset-kinds/1"),
            ("DELETE", "/admin/asset-kinds/1"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn asset_record_types_config_routes_registered() {
    assert_config_registers(
        crate::handlers::asset_record_types::config,
        &[
            ("GET", "/admin/asset-record-types"),
            ("POST", "/admin/asset-record-types"),
            ("GET", "/admin/asset-record-types/1"),
            ("PUT", "/admin/asset-record-types/1"),
            ("DELETE", "/admin/asset-record-types/1"),
            ("POST", "/admin/asset-record-types/1/archive"),
            ("POST", "/admin/asset-record-types/1/restore"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn asset_statuses_config_routes_registered() {
    assert_config_registers(
        crate::handlers::asset_statuses::config,
        &[
            ("GET", "/admin/asset-statuses"),
            ("POST", "/admin/asset-statuses"),
            ("PUT", "/admin/asset-statuses/order"),
            ("GET", "/admin/asset-statuses/1"),
            ("PUT", "/admin/asset-statuses/1"),
            ("DELETE", "/admin/asset-statuses/1"),
            ("POST", "/admin/asset-statuses/1/archive"),
            ("POST", "/admin/asset-statuses/1/restore"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn imports_config_routes_registered() {
    assert_config_registers(
        crate::handlers::imports::config,
        &[
            ("GET", "/admin/import"),
            ("POST", "/admin/import"),
            ("GET", "/admin/import/fields"),
            ("GET", "/admin/import/answers"),
            ("DELETE", "/admin/import/answers"),
            ("DELETE", "/admin/import/answers/1"),
            ("GET", "/admin/import/template/1"),
            ("PUT", "/admin/import/1/source"),
            ("PUT", "/admin/import/1/type"),
            ("PUT", "/admin/import/1/mapping"),
            ("POST", "/admin/import/1/commit"),
            ("GET", "/admin/import/1/values"),
            ("PUT", "/admin/import/1/values"),
            ("POST", "/admin/import/1/values/preview"),
            ("GET", "/admin/import/1/rows"),
            ("GET", "/admin/import/1/error-report"),
            ("GET", "/admin/import/1/remove-created"),
            ("POST", "/admin/import/1/remove-created"),
            ("GET", "/admin/import/1/previous-values"),
            ("POST", "/admin/import/1/restore"),
            ("POST", "/admin/import/1/next-sheet"),
            ("POST", "/admin/import/1/invites"),
            ("GET", "/admin/import/1"),
            ("DELETE", "/admin/import/1"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn feature_flags_config_routes_registered() {
    assert_config_registers(
        crate::handlers::feature_flags::config,
        &[
            ("GET", "/feature-flags"),
            ("PATCH", "/admin/feature-flags"),
            ("PUT", "/admin/feature-flags"),
            ("PATCH", "/admin/feature-flags/users/1"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn backup_config_routes_registered() {
    assert_config_registers(
        crate::handlers::backup::config,
        &[
            ("POST", "/admin/backup/export"),
            ("GET", "/admin/backup/jobs"),
            ("GET", "/admin/backup/jobs/1"),
            ("DELETE", "/admin/backup/jobs/1"),
            ("GET", "/admin/backup/download/1"),
            ("POST", "/admin/backup/restore/upload"),
            ("GET", "/admin/backup/restore/1/preview"),
            ("POST", "/admin/backup/restore/1/preview"),
            ("POST", "/admin/backup/restore/1/execute"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn files_config_routes_registered() {
    assert_config_registers(crate::handlers::files::config, &[("POST", "/upload")]).await;
}

#[actix_web::test]
async fn branding_config_routes_registered() {
    assert_config_registers(
        crate::handlers::branding::config,
        &[
            ("GET", "/workspace/branding"),
            ("GET", "/admin/branding/config"),
            ("PATCH", "/admin/branding/config"),
            ("POST", "/admin/branding/image"),
            ("DELETE", "/admin/branding/image"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn sync_config_routes_registered() {
    assert_config_registers(
        crate::handlers::sync::config,
        &[
            ("GET", "/sync/bootstrap"),
            ("GET", "/sync/delta"),
            ("POST", "/sync/push"),
            ("GET", "/sync/schema"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn microsoft_graph_config_routes_registered() {
    assert_config_registers(
        crate::handlers::microsoft_graph::config,
        &[
            ("POST", "/auth/microsoft/graph"),
            ("POST", "/msgraph/request"),
            ("GET", "/msgraph/users"),
            ("GET", "/msgraph/devices"),
            ("GET", "/msgraph/groups"),
            ("GET", "/msgraph/directory-objects"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn msgraph_integration_config_routes_registered() {
    assert_config_registers(
        crate::handlers::msgraph_integration::config,
        &[
            ("GET", "/integrations/graph/config"),
            ("GET", "/integrations/graph/status"),
            ("POST", "/integrations/graph/test"),
            ("POST", "/integrations/graph/sync"),
            ("GET", "/integrations/graph/progress/1"),
            ("GET", "/integrations/graph/active-syncs"),
            ("GET", "/integrations/graph/last-sync"),
            ("POST", "/integrations/graph/cancel/1"),
            ("GET", "/integrations/graph/entra-object-id/1"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn guest_config_routes_registered() {
    assert_config_registers(
        crate::handlers::guest::config,
        &[
            ("GET", "/settings"),
            ("POST", "/tickets"),
            ("POST", "/files/temp"),
            ("GET", "/docs"),
            ("GET", "/docs/search"),
            ("GET", "/docs/1"),
            ("POST", "/unsubscribe"),
            ("GET", "/unsubscribe"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn portal_auth_config_routes_registered() {
    assert_config_registers(
        crate::handlers::portal::auth_config,
        &[
            ("POST", "/magic-link"),
            ("GET", "/callback"),
            ("POST", "/refresh"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn portal_sso_auth_config_routes_registered() {
    assert_config_registers(
        crate::handlers::portal_sso::auth_config,
        &[
            ("GET", "/sso"),
            ("GET", "/sso/start"),
            ("GET", "/sso/callback"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn portal_config_routes_registered() {
    assert_config_registers(
        crate::handlers::portal::config,
        &[
            ("GET", "/tickets"),
            ("POST", "/tickets"),
            ("GET", "/tickets/1"),
            ("POST", "/tickets/1/comments"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn internal_workspaces_config_routes_registered() {
    assert_config_registers(
        crate::handlers::internal_workspaces::config,
        &[
            ("POST", "/workspaces/create"),
            ("POST", "/workspaces/1/upsert_projected_user"),
            ("POST", "/workspaces/1/seat_limit"),
            ("POST", "/workspaces/1/billing"),
            ("POST", "/workspaces/1/members/set_role"),
            ("POST", "/workspaces/1/members/revoke_sessions"),
            ("PATCH", "/workspaces/1/custom-domain"),
            ("GET", "/workspaces/1/provisioning"),
            ("POST", "/workspaces/1/restore"),
            ("DELETE", "/workspaces/1"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn auth_config_routes_registered() {
    assert_config_registers(
        crate::handlers::auth::config,
        &[
            ("POST", "/login"),
            ("POST", "/logout"),
            ("POST", "/mfa-login"),
            ("POST", "/recovery-login"),
            ("POST", "/mfa-setup-login"),
            ("POST", "/mfa-enable-login"),
            ("POST", "/passkey-setup-login/start"),
            ("POST", "/passkey-setup-login/finish"),
            ("POST", "/refresh"),
            ("POST", "/password-reset/request"),
            ("POST", "/password-reset/complete"),
            ("POST", "/invitation/validate"),
            ("POST", "/invitation/accept"),
            ("POST", "/invitation/confirm-guest"),
            ("GET", "/providers"),
            ("POST", "/oauth/authorize"),
            ("GET", "/oauth/callback"),
            ("POST", "/oauth/logout"),
            ("GET", "/native-oidc-config"),
            ("POST", "/oidc/native-login"),
            ("GET", "/me"),
            ("POST", "/change-password"),
            ("POST", "/oauth/connect"),
            ("GET", "/sessions"),
            ("DELETE", "/sessions/others"),
            ("DELETE", "/sessions/1"),
            ("POST", "/mfa/setup"),
            ("POST", "/mfa/verify-setup"),
            ("POST", "/mfa/enable"),
            ("POST", "/mfa/disable"),
            ("POST", "/mfa/regenerate-backup-codes"),
            ("GET", "/mfa/status"),
            ("POST", "/passkeys/login/start"),
            ("POST", "/passkeys/login/finish"),
            ("POST", "/passkeys/register/start"),
            ("POST", "/passkeys/register/finish"),
            ("GET", "/passkeys"),
            ("PATCH", "/passkeys/1"),
            ("DELETE", "/passkeys/1"),
        ],
    )
    .await;
}

#[actix_web::test]
async fn hosted_login_config_routes_registered() {
    assert_config_registers(
        crate::startup::hosted_login_config,
        &[("GET", "/login"), ("GET", "/login/"), ("HEAD", "/login")],
    )
    .await;
}
