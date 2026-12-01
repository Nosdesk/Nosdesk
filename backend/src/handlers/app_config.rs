//! Public, instance-level frontend bootstrap config.
//!
//! Served unauthenticated and fetched once at app startup so the SPA can pick
//! its routing topology before it builds the router. This is instance-global
//! (identical for every workspace); per-workspace config lives behind auth.

use actix_web::{web, HttpResponse, Responder};
use serde_json::json;

use crate::utils::map_tiles::MapTiles;

/// The oldest mobile app this server works with. Raise it when a server change
/// breaks an app release still in the stores. 1.1.5: an older app can't sign a
/// requester in (they move to the portal) and reads plugin `api.fetch` bodies
/// in the old shape.
const MIN_APP_VERSION: &str = "1.1.5";

/// GET /api/config — instance-level config the frontend needs before auth.
///
/// `workspace_routing` tells the SPA where the workspace lives in the URL:
/// `"path"` for the single-origin agent app (slug in the path, Model C) and
/// `"host"` for the subdomain / self-hosted model. Derived from the same
/// selection-resolution switch the backend auth gate reads, so the client's
/// routing and the server's workspace resolution never disagree.
///
/// `deployment_mode` (`"hosted"` | `"self_hosted"`) lets the SPA render
/// deployment-aware admin UI, e.g. hiding the platform SMTP relay panel on
/// hosted (it's Nosdesk-managed infra, not a tenant concern). Not sensitive:
/// hosted vs self-host is observable from the surface anyway.
///
/// `ticket_numbers` says tickets carry a per-workspace `number` that URLs
/// use. The mobile app can reach servers older than that, where a URL's
/// ticket number is its id.
///
/// `server_version` and `min_app_version` let the store app refuse a server
/// it can't work with, and tell an outdated app to update. The app is versioned
/// apart from the server and talks to servers of many versions.
///
/// `location_enabled`, `tile_base` and `tile_archive_version` appear only while
/// the operator has location on (`LOCATION_ENABLED`): `tile_base` is where map
/// tiles come from, or null when tiles are off, and `tile_archive_version` the
/// version tile URLs carry. Location off, none of them is sent.
pub async fn get_public_config(tiles: Option<web::Data<MapTiles>>) -> impl Responder {
    let workspace_routing = if crate::middleware::workspace_context::selection_resolution_enabled()
    {
        "path"
    } else {
        "host"
    };
    let deployment_mode = match crate::middleware::DeploymentMode::current() {
        crate::middleware::DeploymentMode::Hosted => "hosted",
        crate::middleware::DeploymentMode::SelfHosted => "self_hosted",
    };
    // Forwarding-based inbound email is available only when the instance has an
    // inbound domain configured (the hosted SES-receiving path); the admin UI
    // uses this to show or hide the forwarding channel type.
    let inbound_forwarding_enabled = std::env::var("NOSDESK_INBOUND_DOMAIN")
        .map(|s| !s.is_empty())
        .unwrap_or(false);
    // The control-plane dashboard base URL (hosted mode), where members are
    // added and managed (Workspaces -> Staff). Empty when unset; the SPA renders
    // the in-app "add member" hand-off link only when this is present.
    let control_plane_url = std::env::var("CONTROL_PLANE_URL").unwrap_or_default();
    // The signed-in person's own Nosdesk account settings (hosted), where staff
    // change their name, avatar, email addresses and sign-in.
    let account_url = crate::utils::nosdesk_account::account_settings_url().unwrap_or_default();
    // Hosted: the domain each workspace's portal sits under
    // (`<slug>.<portal_domain>`), so the app can open a requester's portal from
    // the short name they know. Empty on self-hosted.
    let portal_domain = match crate::middleware::DeploymentMode::current() {
        crate::middleware::DeploymentMode::Hosted => {
            crate::utils::tenant_origin::tenant_domain().unwrap_or_default()
        }
        crate::middleware::DeploymentMode::SelfHosted => String::new(),
    };
    let mut config = json!({
        "workspace_routing": workspace_routing,
        "deployment_mode": deployment_mode,
        "inbound_forwarding_enabled": inbound_forwarding_enabled,
        "control_plane_url": control_plane_url,
        "account_url": account_url,
        "portal_domain": portal_domain,
        "ticket_numbers": true,
        "server_version": env!("CARGO_PKG_VERSION"),
        "min_app_version": MIN_APP_VERSION,
        // The largest attachment `/upload` accepts, so a client can refuse a
        // bigger file before reading any of it.
        "max_file_size_mb": crate::utils::file_validation::get_max_file_size() / (1024 * 1024),
        // Extensions `/upload` refuses whatever the file holds, for the same
        // check before sending.
        "blocked_file_extensions": crate::utils::file_validation::blocked_extensions(),
        // `POST /api/files/token` mints a file token the file routes accept in
        // `?token=`, so the app can play a video straight from the server.
        // An app on an older server keeps loading through its own proxy.
        "file_tokens": true,
    });
    if let (Some(tiles), Some(fields)) = (tiles, config.as_object_mut()) {
        if tiles.enabled() {
            fields.insert("location_enabled".into(), json!(true));
            fields.insert(
                "tile_base".into(),
                json!(tiles.tile_base().map(|t| t.base())),
            );
            fields.insert(
                "tile_archive_version".into(),
                json!(tiles.archive_version()),
            );
        }
    }
    HttpResponse::Ok().json(config)
}

#[cfg(test)]
mod tests {
    use actix_web::{test, web, App};

    #[actix_web::test]
    async fn reports_the_server_version_and_the_oldest_app_it_accepts() {
        let app = test::init_service(
            App::new().route("/api/config", web::get().to(super::get_public_config)),
        )
        .await;
        let body: serde_json::Value = test::call_and_read_body_json(
            &app,
            test::TestRequest::get().uri("/api/config").to_request(),
        )
        .await;
        assert_eq!(body["server_version"], env!("CARGO_PKG_VERSION"));
        assert_eq!(body["min_app_version"], "1.1.5");
        assert_eq!(body["file_tokens"], true);
        assert_eq!(
            body["max_file_size_mb"],
            crate::utils::file_validation::get_max_file_size() / (1024 * 1024)
        );
        let blocked = body["blocked_file_extensions"]
            .as_array()
            .expect("blocked_file_extensions");
        assert!(blocked.iter().any(|e| e == "exe"), "{blocked:?}");
        assert!(blocked.iter().all(|e| e
            .as_str()
            .is_some_and(|s| !s.starts_with('.') && s == s.to_lowercase())));
        // Location off: nothing about it is sent.
        assert!(body.get("location_enabled").is_none());
        assert!(body.get("tile_base").is_none());
        assert!(body.get("tile_archive_version").is_none());
    }

    async fn config_with(tiles: super::MapTiles) -> serde_json::Value {
        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(tiles))
                .route("/api/config", web::get().to(super::get_public_config)),
        )
        .await;
        test::call_and_read_body_json(
            &app,
            test::TestRequest::get().uri("/api/config").to_request(),
        )
        .await
    }

    #[actix_web::test]
    async fn the_tile_base_is_sent_only_while_location_is_on() {
        use crate::utils::map_tiles::TileBase;

        let off = config_with(super::MapTiles::off()).await;
        assert!(off.get("location_enabled").is_none());
        assert!(off.get("tile_base").is_none());
        assert!(off.get("tile_archive_version").is_none());

        let on = config_with(super::MapTiles::on(TileBase::from_setting(None))).await;
        assert_eq!(on["location_enabled"], true);
        assert_eq!(on["tile_base"], "https://maps.nosdesk.com");
        assert_eq!(on["tile_archive_version"], "20261103");

        let newer = super::MapTiles::on(TileBase::from_setting(None))
            .with_archive_version(Some("20270101"));
        assert_eq!(config_with(newer).await["tile_archive_version"], "20270101");

        let no_tiles = config_with(super::MapTiles::on(None)).await;
        assert_eq!(no_tiles["location_enabled"], true);
        assert!(no_tiles["tile_base"].is_null());
    }
}
