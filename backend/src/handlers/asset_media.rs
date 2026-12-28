//! Asset media endpoints.
//!
//! Asset photos and documents (service reports, invoices) live outside the
//! ticket-comment attachment model so authorization, storage paths, and sync
//! visibility can follow asset ownership directly instead of borrowing
//! ticket/comment semantics.

use std::sync::Arc;

use actix_multipart::Multipart;
use actix_web::{web, HttpRequest, HttpResponse, Responder};
use diesel::OptionalExtension;
use serde::Deserialize;
use serde_json::json;
use tracing::{error, warn};

use crate::db::Pool;
use crate::errors::{self, ApiError};
use crate::extractors::{AuthContext, ScopedStorage, TenantConn};
use crate::handlers::files::{authorize_at_owning_workspace, serve_named_or_not_found};
use crate::models::{AssetMedia, AssetMediaUpdate, NewAssetMedia};
use crate::repository::{asset_media as repo, assets as assets_repo};
use crate::services::upload_intake::{self as intake, Part, UploadPolicy};
use crate::utils::image::generate_asset_media_thumbnail;
use crate::utils::storage::{Caching, Storage, WorkspaceScopedStorage};

const ASSET_MEDIA_THUMB_SIZE: u32 = 320;
const MAX_IMAGE_SIZE: usize = 10 * 1024 * 1024;

const DOCX: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
const XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
const PPTX: &str = "application/vnd.openxmlformats-officedocument.presentationml.presentation";
const ODT: &str = "application/vnd.oasis.opendocument.text";
const ODS: &str = "application/vnd.oasis.opendocument.spreadsheet";
const ODP: &str = "application/vnd.oasis.opendocument.presentation";
const ZIP: &str = "application/zip";
const OLE: &str = "application/x-ole-storage";
/// What `FileValidator::validate_file` reports when no signature matches.
const UNKNOWN: &str = "application/octet-stream";

/// Document types an asset accepts besides images: extension, the MIME it is
/// stored as, and the magic-byte MIMEs its content may sniff as. Office files
/// are ZIP or OLE containers, which the sniffer can report generically; text
/// formats have no signature at all.
const DOCUMENT_TYPES: &[(&str, &str, &[&str])] = &[
    ("pdf", "application/pdf", &["application/pdf"]),
    ("doc", "application/msword", &["application/msword", OLE]),
    ("docx", DOCX, &[DOCX, ZIP]),
    (
        "xls",
        "application/vnd.ms-excel",
        &["application/vnd.ms-excel", OLE],
    ),
    ("xlsx", XLSX, &[XLSX, ZIP]),
    (
        "ppt",
        "application/vnd.ms-powerpoint",
        &["application/vnd.ms-powerpoint", OLE],
    ),
    ("pptx", PPTX, &[PPTX, ZIP]),
    ("odt", ODT, &[ODT, ZIP]),
    ("ods", ODS, &[ODS, ZIP]),
    ("odp", ODP, &[ODP, ZIP]),
    ("rtf", "application/rtf", &["application/rtf"]),
    ("txt", "text/plain", &[UNKNOWN]),
    ("csv", "text/csv", &[UNKNOWN]),
];

/// The `asset_media.kind` an upload is stored as. Only photos get a thumbnail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MediaKind {
    Photo,
    Document,
}

impl MediaKind {
    fn as_str(self) -> &'static str {
        match self {
            MediaKind::Photo => "photo",
            MediaKind::Document => "document",
        }
    }
}

/// Classify an upload that already passed `FileValidator::validate_file`,
/// from its first 8 KiB (`head`) and its size. Images are photos whatever
/// their name; anything else must carry a listed document extension and
/// sniff as that type. Returns the kind and the MIME to store, or the
/// refusal message.
pub(crate) fn classify_upload(
    head: &[u8],
    size: u64,
    detected_mime: &str,
    filename: &str,
) -> Result<(MediaKind, String), &'static str> {
    const REFUSED: &str = "Only images, PDFs, office documents, and text files are allowed";
    if detected_mime.starts_with("image/") {
        if size > MAX_IMAGE_SIZE as u64 {
            return Err("Image too large (max 10MB)");
        }
        return Ok((MediaKind::Photo, detected_mime.to_string()));
    }
    let ext = std::path::Path::new(filename)
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .ok_or(REFUSED)?;
    let (_, stored_mime, sniffs_as) = DOCUMENT_TYPES
        .iter()
        .find(|(e, _, _)| *e == ext)
        .ok_or(REFUSED)?;
    if !sniffs_as.contains(&detected_mime) {
        return Err(REFUSED);
    }
    // No signature to check for text: refuse binary content wearing a .txt.
    if detected_mime == UNKNOWN && head.iter().take(8192).any(|b| *b == 0) {
        return Err(REFUSED);
    }
    Ok((MediaKind::Document, (*stored_mime).to_string()))
}

#[derive(Debug, Deserialize)]
pub struct UpdateAssetMediaBody {
    pub sort_order: Option<i32>,
    pub caption: Option<Option<String>>,
}

pub async fn list_for_asset(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<i32>,
) -> impl Responder {
    let asset_id = path.into_inner();
    match tc.run(|conn| {
        crate::handlers::assets::require_asset_visible(conn, &auth, asset_id)?;
        assets_repo::get_device_by_id(conn, asset_id)?;
        repo::list_for_asset(conn, asset_id)
    }) {
        Ok(mut rows) => {
            // Records are staff-only, and so are their files.
            if !auth.can_handle_tickets() {
                rows.retain(|r| r.record_id.is_none());
            }
            HttpResponse::Ok().json(rows)
        }
        Err(diesel::result::Error::NotFound) => {
            errors::not_found_msg(format!("Asset {asset_id} not found"))
        }
        Err(e) => {
            error!(asset_id, error = ?e, "failed to list asset media");
            errors::internal("Failed to load asset media")
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct UploadQuery {
    /// A record of the asset's the files belong to.
    pub record_id: Option<i32>,
}

/// `POST /api/assets/{id}/media`, with `?record_id=` to make the files a
/// record's as well as the asset's.
pub async fn upload_for_asset(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<i32>,
    query: web::Query<UploadQuery>,
    req: HttpRequest,
    payload: Multipart,
    storage: ScopedStorage,
) -> Result<HttpResponse, actix_web::Error> {
    if !auth.can_handle_tickets() {
        return Err(ApiError::Forbidden(
            "Forbidden: Only technicians and administrators can upload asset media".into(),
        )
        .into());
    }

    let asset_id = path.into_inner();
    tc.run(|conn| assets_repo::get_device_by_id(conn, asset_id))
        .map_err(|e| match e {
            diesel::result::Error::NotFound => crate::errors::not_found_error("Asset not found"),
            other => {
                error!(asset_id, error = ?other, "failed to load asset before media upload");
                crate::errors::internal_error("Failed to load asset")
            }
        })?;
    let record_id = query.into_inner().record_id;
    if let Some(record_id) = record_id {
        let record = tc
            .run(|conn| crate::repository::asset_records::get(conn, record_id))
            .map_err(|e| {
                error!(asset_id, error = ?e, "failed to load the record before a media upload");
                crate::errors::internal_error("Failed to load the record")
            })?;
        if record.is_none_or(|r| r.asset_id != asset_id) {
            return Err(crate::errors::not_found_error("Record not found"));
        }
    }

    let policy = UploadPolicy::asset_media(asset_id);
    let mut upload =
        intake::area(&req).multipart(intake::content_length(&req), payload, &policy)?;
    let mut uploaded = Vec::new();

    while let Some(part) = upload.next().await? {
        let Part::File(file) = part else { continue };

        let (kind, stored_mime) =
            classify_upload(file.head(), file.size, &file.mime, &file.sanitized_name)
                .map_err(crate::errors::bad_request_error)?;

        let stored_file = storage
            .0
            .store_file_from_path(file.path(), &file.sanitized_name, &stored_mime, &policy.folder)
            .await
            .map_err(|e| {
                error!(asset_id, error = ?e, filename = %file.sanitized_name, "failed to store asset media");
                crate::errors::internal_error("Failed to store file")
            })?;

        let url = format!("/api/files/assets/{asset_id}/media/{}", stored_file.id);
        let thumb_stem = stored_file
            .id
            .split_once('_')
            .map(|(stem, _)| stem)
            .unwrap_or(stored_file.id.as_str());
        // A photo is at most 10 MB: it decodes in memory.
        let thumbnail = match kind {
            MediaKind::Photo => match tokio::fs::read(file.path()).await {
                Ok(bytes) => generate_asset_media_thumbnail(&bytes, ASSET_MEDIA_THUMB_SIZE).await,
                Err(e) => {
                    warn!(asset_id, error = %e, "failed to read a spooled asset photo for its thumbnail");
                    None
                }
            },
            MediaKind::Document => None,
        };
        let thumbnail_url = if let Some(webp) = thumbnail {
            let thumb_path = format!("assets/{asset_id}/media/thumb/{thumb_stem}.webp");
            match storage.0.put_file(&webp, &thumb_path, "image/webp").await {
                Ok(_) => Some(format!(
                    "/api/files/assets/{asset_id}/media/thumb/{thumb_stem}.webp"
                )),
                Err(e) => {
                    warn!(asset_id, error = ?e, thumb_path = %thumb_path, "failed to store asset media thumbnail");
                    None
                }
            }
        } else {
            None
        };
        let new_media = NewAssetMedia {
            asset_id,
            url,
            thumbnail_url,
            name: file.display_name.clone(),
            file_size: Some(file.size as i64),
            mime_type: Some(stored_mime),
            checksum: Some(file.sha256.clone()),
            kind: kind.as_str().to_string(),
            sort_order: 0,
            caption: None,
            uploaded_by: Some(auth.user_uuid),
            record_id,
        };

        let stored_url = new_media.url.clone();
        let stored_thumb = new_media.thumbnail_url.clone();
        let row = match tc.run(|conn| repo::create(conn, new_media)) {
            Ok(row) => row,
            Err(e) => {
                // No row points at the stored file: take it away again.
                remove_stored_paths(&storage, asset_id, &stored_url, stored_thumb.as_deref()).await;
                return Err(match e {
                    // The record went away while the file came in.
                    diesel::result::Error::DatabaseError(
                        diesel::result::DatabaseErrorKind::ForeignKeyViolation,
                        info,
                    ) if info.constraint_name() == Some("asset_media_record_id_fkey") => {
                        crate::errors::not_found_error("Record not found")
                    }
                    other => {
                        error!(asset_id, error = ?other, "failed to create asset media row");
                        crate::errors::internal_error("Failed to create asset media")
                    }
                });
            }
        };
        uploaded.push(row);
    }

    Ok(HttpResponse::Created().json(uploaded))
}

pub async fn update_media(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<(i32, i32)>,
    body: web::Json<UpdateAssetMediaBody>,
) -> impl Responder {
    if !auth.can_handle_tickets() {
        return errors::forbidden(
            "Forbidden: Only technicians and administrators can update asset media",
        );
    }
    let (asset_id, media_id) = path.into_inner();
    let body = body.into_inner();
    // An all-absent body would compile a column-less UPDATE, which
    // Diesel rejects at runtime ("There are no changes to save"). A
    // `caption: null` is still a change (clear it), so only guard the
    // case where neither field was supplied.
    if body.sort_order.is_none() && body.caption.is_none() {
        return errors::bad_request("No asset media fields to update");
    }
    let update = AssetMediaUpdate {
        sort_order: body.sort_order,
        caption: body.caption,
    };
    match tc.run(|conn| {
        let row = repo::get_by_id(conn, media_id)?;
        if row.asset_id != asset_id {
            return Err(diesel::result::Error::NotFound);
        }
        repo::update(conn, media_id, update)
    }) {
        Ok(row) => HttpResponse::Ok().json(row),
        Err(diesel::result::Error::NotFound) => {
            errors::not_found_msg(format!("Asset media {media_id} not found"))
        }
        Err(e) => {
            error!(asset_id, media_id, error = ?e, "failed to update asset media");
            errors::internal("Failed to update asset media")
        }
    }
}

pub async fn delete_media(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<(i32, i32)>,
    storage: ScopedStorage,
) -> impl Responder {
    if !auth.can_handle_tickets() {
        return errors::forbidden(
            "Forbidden: Only technicians and administrators can delete asset media",
        );
    }
    let (asset_id, media_id) = path.into_inner();
    let deleted = match tc.run(|conn| {
        let row = repo::get_by_id(conn, media_id)?;
        if row.asset_id != asset_id {
            return Err(diesel::result::Error::NotFound);
        }
        repo::delete(conn, media_id)
    }) {
        Ok(Some(row)) => row,
        Ok(None) | Err(diesel::result::Error::NotFound) => {
            return errors::not_found_msg(format!("Asset media {media_id} not found"));
        }
        Err(e) => {
            error!(asset_id, media_id, error = ?e, "failed to delete asset media");
            return errors::internal("Failed to delete asset media");
        }
    };

    remove_stored_objects(&storage, &deleted).await;
    HttpResponse::Ok().json(json!({ "deleted": true }))
}

/// Delete a deleted media row's stored file and thumbnail. A failure is
/// logged and left behind: the row is already gone.
pub(crate) async fn remove_stored_objects(storage: &ScopedStorage, deleted: &AssetMedia) {
    remove_stored_paths(
        storage,
        deleted.asset_id,
        &deleted.url,
        deleted.thumbnail_url.as_deref(),
    )
    .await;
}

/// Delete the stored file at `url` and the thumbnail at `thumbnail_url`.
async fn remove_stored_paths(
    storage: &ScopedStorage,
    asset_id: i32,
    url: &str,
    thumbnail_url: Option<&str>,
) {
    if let Some(filename) = url.rsplit('/').next() {
        let path = format!("assets/{asset_id}/media/{filename}");
        if let Err(e) = storage.0.delete_file(&path).await {
            warn!(asset_id, path = %path, error = ?e, "failed to delete asset media object");
        }
    }
    if let Some(thumb_url) = thumbnail_url {
        let prefix = format!("/api/files/assets/{asset_id}/media/");
        if let Some(tail) = thumb_url.strip_prefix(&prefix) {
            let path = format!("assets/{asset_id}/media/{tail}");
            if let Err(e) = storage.0.delete_file(&path).await {
                warn!(asset_id, path = %path, error = ?e, "failed to delete asset media thumbnail");
            }
        }
    }
}

/// `GET /api/files/assets/{asset_id}/media/{filename}`. An `<img>` loads it
/// without the workspace selection header, so the workspace comes from the
/// asset (see `authorize_at_owning_workspace`, which also admits only agent-app
/// members). Any such member may see an asset's media, as with the media list.
pub async fn serve_asset_media_file(
    path: web::Path<(i32, String)>,
    req: HttpRequest,
    pool: web::Data<Pool>,
    auth: AuthContext,
    base_storage: web::Data<Arc<dyn Storage>>,
) -> Result<HttpResponse, actix_web::Error> {
    let (asset_id, filename) = path.into_inner();
    let url = format!("/api/files/assets/{asset_id}/media/{filename}");
    let (workspace_id, name) = authorize_at_owning_workspace(
        &pool,
        &auth,
        |c| assets_repo::asset_workspace_id(c, asset_id),
        |c, _, _| {
            // A requester not shown this asset reads it as missing.
            if !crate::handlers::assets::asset_sight_for(c, &auth).sees_asset(c, asset_id)? {
                return Ok(None);
            }
            // Read again under the pin: the asset must be in this workspace.
            if assets_repo::get_device_by_id(c, asset_id)
                .optional()?
                .is_none()
            {
                return Ok(None);
            }
            // Named as uploaded for download; a thumbnail has no row.
            Ok(Some(repo::name_by_url(c, asset_id, &url)?))
        },
    )?;
    let storage = WorkspaceScopedStorage::arc(base_storage.get_ref().clone(), workspace_id);

    let file_path = format!("assets/{asset_id}/media/{filename}");
    serve_named_or_not_found(storage, &file_path, &req, Caching::Private, name.as_deref()).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn images_are_photos_whatever_their_name() {
        let (kind, mime) =
            classify_upload(b"png", b"png".len() as u64, "image/png", "scan.pdf").unwrap();
        assert_eq!(kind, MediaKind::Photo);
        assert_eq!(mime, "image/png");
    }

    #[test]
    fn oversized_images_are_refused() {
        let size = MAX_IMAGE_SIZE as u64 + 1;
        assert!(classify_upload(b"\xff\xd8\xff", size, "image/jpeg", "photo.jpg").is_err());
    }

    #[test]
    fn documents_must_sniff_as_their_extension() {
        let (kind, mime) = classify_upload(
            b"%PDF-1.7",
            b"%PDF-1.7".len() as u64,
            "application/pdf",
            "Service-Report.PDF",
        )
        .unwrap();
        assert_eq!(kind, MediaKind::Document);
        assert_eq!(mime, "application/pdf");

        // A generic ZIP sniff is fine for OOXML, which is a ZIP container.
        let (kind, mime) = classify_upload(b"PK", b"PK".len() as u64, ZIP, "invoice.docx").unwrap();
        assert_eq!(kind, MediaKind::Document);
        assert_eq!(mime, DOCX);

        // A PDF renamed .docx, or a ZIP named .pdf, is refused.
        assert!(classify_upload(
            b"%PDF",
            b"%PDF".len() as u64,
            "application/pdf",
            "invoice.docx"
        )
        .is_err());
        assert!(classify_upload(b"PK", b"PK".len() as u64, ZIP, "invoice.pdf").is_err());
    }

    #[test]
    fn text_files_need_text_content() {
        let (kind, mime) = classify_upload(
            b"serial,date\n1,2",
            b"serial,date\n1,2".len() as u64,
            UNKNOWN,
            "log.csv",
        )
        .unwrap();
        assert_eq!(kind, MediaKind::Document);
        assert_eq!(mime, "text/csv");
        assert!(classify_upload(
            b"\x7fELF\0\0",
            b"\x7fELF\0\0".len() as u64,
            UNKNOWN,
            "notes.txt"
        )
        .is_err());
    }

    #[test]
    fn unlisted_types_are_refused() {
        assert!(classify_upload(b"PK", b"PK".len() as u64, ZIP, "bundle.zip").is_err());
        assert!(classify_upload(b"<html>", b"<html>".len() as u64, UNKNOWN, "page.html").is_err());
        assert!(classify_upload(b"data", b"data".len() as u64, UNKNOWN, "no-extension").is_err());
        assert!(classify_upload(b"ID3", b"ID3".len() as u64, "audio/mpeg", "song.mp3").is_err());
    }
}
