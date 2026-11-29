//! The helpdesk import's wizard API (`services::imports::helpdesk::job`).
//! Workspace admins only, on the request's workspace. Every route answers
//! with the job as `GET /admin/import/{id}` does, or with the step's data.
//!
//! - `POST /admin/import?type=helpdesk&source=bundle|zendesk[&subdomain=][&again=]`:
//!   upload (streamed, capped), then the survey runs in the background.
//! - `GET /admin/import/{id}/helpdesk/survey`
//! - `GET|PUT /admin/import/{id}/helpdesk/people`
//! - `GET|PUT /admin/import/{id}/helpdesk/mapping`
//! - `POST /admin/import/{id}/helpdesk/check`, then `GET .../plan` and
//!   `GET .../samples`
//! - `POST /admin/import/{id}/helpdesk/run`
//! - `GET /admin/import/{id}/helpdesk/report`
//! - `GET|POST /admin/import/{id}/helpdesk/remove`
//! - `POST /admin/import/{id}/helpdesk/cancel`

// Every helper here answers with the response that refuses the step, as the
// other import handlers' do; boxing it would buy nothing on this path.
#![allow(clippy::result_large_err)]

use std::sync::Arc;

use actix_multipart::Multipart;
use actix_web::{web, HttpRequest, HttpResponse};
use futures::TryStreamExt;
use serde::Deserialize;
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::db::Pool;
use crate::errors;
use crate::extractors::{AuthContext, ScopedStorage, TenantConn};
use crate::handlers::imports::{job_response, refused_response, stored_filename};
use crate::models::{ImportJob, ImportJobUpdate, NewImportJob};
use crate::repository::imports as repo;
use crate::services::imports::helpdesk::job::{
    self, Input, JobSource, MappingChoices, PeopleChoices, WizardOptions, JOB_TYPE,
};
use crate::services::imports::helpdesk::{limits, loader, remove, workdir};
use crate::services::imports::refusal::Refused;
use crate::services::search::SearchService;
use crate::services::upload_intake::spool;
use crate::utils::file_validation::FileValidator;
use crate::utils::storage::Storage;

const FORBIDDEN: &str = "Import requires workspace admin";

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/admin/import/{id}/helpdesk/survey", web::get().to(survey))
        .service(
            web::resource("/admin/import/{id}/helpdesk/people")
                .route(web::get().to(get_people))
                .route(web::put().to(put_people)),
        )
        .service(
            web::resource("/admin/import/{id}/helpdesk/mapping")
                .route(web::get().to(get_mapping))
                .route(web::put().to(put_mapping)),
        )
        .route("/admin/import/{id}/helpdesk/check", web::post().to(check))
        .route("/admin/import/{id}/helpdesk/plan", web::get().to(plan))
        .route(
            "/admin/import/{id}/helpdesk/samples",
            web::get().to(samples),
        )
        .route("/admin/import/{id}/helpdesk/run", web::post().to(run))
        .route("/admin/import/{id}/helpdesk/report", web::get().to(report))
        .route("/admin/import/{id}/helpdesk/cancel", web::post().to(cancel))
        .service(
            web::resource("/admin/import/{id}/helpdesk/remove")
                .route(web::get().to(removal_preview))
                .route(web::post().to(remove_import)),
        );
}

/// The upload cap, when an app sets one other than the configured one (the
/// tests, to send a file past it).
#[derive(Debug, Clone, Copy)]
pub struct UploadCap(pub u64);

/// The people bound, when an app sets one other than the configured one
/// (the tests, to send an export past it).
#[derive(Debug, Clone, Copy)]
pub struct MaxPeople(pub u64);

/// The tickets bound, when an app sets one other than the configured one
/// (the tests, to send an export past it).
#[derive(Debug, Clone, Copy)]
pub struct MaxTickets(pub u64);

/// The record bound, when an app sets one other than the configured one
/// (the tests, to send a record past it).
#[derive(Debug, Clone, Copy)]
pub struct MaxRecordBytes(pub u64);

/// A slot for a memory-heavy step (survey, check or run) from the app's
/// slots (the tests' own) or the process's, or the refusal naming why
/// there is none.
fn take_slot(req: &HttpRequest) -> Result<limits::StepSlot, HttpResponse> {
    req.app_data::<web::Data<limits::StepSlots>>()
        .map_or_else(limits::StepSlots::global, |s| s.get_ref().clone())
        .take()
        .map_err(|r| errors::conflict_with_code(r.message, r.code))
}

fn not_found(id: Uuid) -> HttpResponse {
    errors::not_found_msg(format!("import job {id} not found"))
}

fn conflict(message: impl Into<String>) -> HttpResponse {
    errors::conflict(message.into())
}

/// What the admin is told when a step fails on the server's side: the
/// detail goes to the log, never an internal error or a path.
const FAILED_HERE: &str =
    "The import stopped on the server. Run it again; nothing is written twice.";

/// A load failure as the admin reads it.
fn public_error(id: Uuid, e: &loader::LoadError) -> String {
    if let Some(why) = e.refusal() {
        return why;
    }
    match e {
        loader::LoadError::Cancelled => job::CANCELLED.to_string(),
        other => {
            error!(id = %id, error = %other, "a helpdesk import step failed");
            FAILED_HERE.to_string()
        }
    }
}

/// What a background step needs, captured from the request that started it.
#[derive(Clone)]
struct Step {
    tc: TenantConn,
    pool: Pool,
    /// The deployment's storage, for the loader (which scopes it itself).
    base: Arc<dyn Storage>,
    /// The workspace's, for the job's own files.
    scoped: Arc<dyn Storage>,
    workspace_id: i32,
    actor: Uuid,
    job_id: Uuid,
    /// The step's id, from `job::begin_step`.
    step_id: Uuid,
}

impl Step {
    fn of(
        req: &HttpRequest,
        tc: &TenantConn,
        storage: &ScopedStorage,
        auth: &AuthContext,
        job_id: Uuid,
    ) -> Result<Self, HttpResponse> {
        let pool = req
            .app_data::<web::Data<Pool>>()
            .map(|p| p.get_ref().clone());
        let base = req
            .app_data::<web::Data<Arc<dyn Storage>>>()
            .map(|s| s.get_ref().clone());
        let workspace_id = tc.workspace_id();
        match (pool, base, workspace_id) {
            (Some(pool), Some(base), Some(workspace_id)) => Ok(Self {
                tc: tc.clone(),
                pool,
                base,
                scoped: storage.get(),
                workspace_id,
                actor: auth.user_uuid,
                job_id,
                step_id: Uuid::nil(),
            }),
            _ => Err(errors::internal("the import can't run here")),
        }
    }

    /// This step of the job just started.
    fn started(mut self, job: &ImportJob) -> Self {
        self.step_id = job.step_id.unwrap_or_else(Uuid::nil);
        self
    }

    fn beat(&self) -> job::StepBeat {
        job::StepBeat::start(self.tc.clone(), self.job_id, self.step_id)
    }

    /// Record how the step ended and that none runs now, unless a cancel,
    /// a stall recovery or a later step has taken the job since. Only then
    /// are `files` stored beside the job and, with `discard`, its unpacked
    /// copy removed, all under the job's row lock ([`job::finish_step`]):
    /// an overtaken step leaves nothing. Whether it was still the job's.
    async fn finish(
        &self,
        update: ImportJobUpdate,
        files: Vec<(String, serde_json::Value)>,
        discard: bool,
    ) -> bool {
        let (id, step, workspace_id) = (self.job_id, self.step_id, self.workspace_id);
        let storage = self.scoped.clone();
        let runtime = tokio::runtime::Handle::current();
        let done = crate::services::imports::documentation::background::db(&self.tc, move |conn| {
            job::finish_step(conn, id, step, update, || {
                for (key, value) in &files {
                    runtime.block_on(put_json(storage.as_ref(), id, key, value));
                }
                if discard {
                    workdir::discard(workspace_id, id);
                }
            })
        })
        .await;
        match done {
            Ok(finished) => finished,
            Err(e) => {
                error!(id = %id, error = ?e, "failed to record a helpdesk import step");
                false
            }
        }
    }

    /// Record the step's progress, while the job still names it.
    async fn record(&self, update: ImportJobUpdate) {
        let (id, step) = (self.job_id, self.step_id);
        let done = crate::services::imports::documentation::background::db(&self.tc, move |conn| {
            repo::update_if_step(conn, id, step, update).map(|_| ())
        })
        .await;
        if let Err(e) = done {
            error!(id = %id, error = ?e, "failed to record a helpdesk import step");
        }
    }
}

async fn put_json(storage: &dyn Storage, id: Uuid, key: &str, value: &serde_json::Value) {
    let bytes = serde_json::to_vec(value).unwrap_or_default();
    if let Err(e) = storage.put_file(&bytes, key, "application/json").await {
        warn!(id = %id, error = ?e, "couldn't store a helpdesk import file");
    }
}

async fn get_json(storage: &dyn Storage, key: &str) -> Option<serde_json::Value> {
    let bytes = storage.get_file(key).await.ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// Load a helpdesk wizard job, putting it back first when its background
/// step died.
fn load(tc: &mut TenantConn, id: Uuid) -> Result<(ImportJob, JobSource), HttpResponse> {
    let read = tc.run(|conn| {
        let job = repo::get(conn, id)?;
        if job::stalled(&job, chrono::Utc::now()) {
            job::settle(conn, id)?;
        }
        repo::get(conn, id)
    });
    match read {
        Ok(job) => match JobSource::of(&job) {
            Some(source) if job.job_type == JOB_TYPE => Ok((job, source)),
            _ => Err(errors::bad_request("this isn't a helpdesk import")),
        },
        Err(diesel::result::Error::NotFound) => Err(not_found(id)),
        Err(e) => {
            error!(id = %id, error = ?e, "failed to load import job");
            Err(errors::internal("failed to load import job"))
        }
    }
}

fn respond(tc: &mut TenantConn, job: ImportJob) -> HttpResponse {
    respond_with(tc, job, actix_web::http::StatusCode::OK)
}

/// 202: a background step started; poll `GET /admin/import/{id}`.
fn respond_started(tc: &mut TenantConn, job: ImportJob) -> HttpResponse {
    respond_with(tc, job, actix_web::http::StatusCode::ACCEPTED)
}

fn respond_with(
    tc: &mut TenantConn,
    job: ImportJob,
    status: actix_web::http::StatusCode,
) -> HttpResponse {
    match tc.run(|conn| job_response(conn, job)) {
        Ok(response) => HttpResponse::build(status).json(response),
        Err(e) => {
            error!(error = ?e, "failed to read an import job");
            errors::internal("failed to read import job")
        }
    }
}

#[derive(Debug, Deserialize)]
struct UploadQuery {
    source: Input,
    #[serde(default)]
    subdomain: Option<String>,
    /// The job whose import this brings new activity across for.
    #[serde(default)]
    again: Option<Uuid>,
}

fn busy(other: Uuid) -> HttpResponse {
    conflict(job::NotStarted::Busy(other).message(&[]))
}

/// `POST /admin/import?type=helpdesk`, from `handlers::imports::upload` once
/// it has checked the caller is an admin.
pub async fn upload(
    mut tc: TenantConn,
    auth: AuthContext,
    storage: ScopedStorage,
    req: HttpRequest,
    mut payload: Multipart,
) -> HttpResponse {
    let query = match web::Query::<UploadQuery>::from_query(req.query_string()) {
        Ok(q) => q.into_inner(),
        Err(_) => {
            return errors::bad_request("say what the file is: source=bundle or source=zendesk")
        }
    };
    // The account as the source names it, stored as Zendesk spells it.
    let subdomain = match (query.source, query.subdomain.as_deref()) {
        (Input::Zendesk, Some(sub)) if !sub.trim().is_empty() => {
            use crate::services::imports::helpdesk::source::HelpdeskSource;
            match crate::services::imports::helpdesk::zendesk::ZendeskSource::for_export(sub) {
                Ok(z) => Some(z.scope()),
                Err(_) => return errors::bad_request("That isn't a Zendesk subdomain."),
            }
        }
        (Input::Zendesk, _) => {
            return errors::bad_request(
                "a Zendesk export needs its subdomain (acme for acme.zendesk.com)",
            )
        }
        (Input::Bundle, _) => None,
    };
    if let Some(again) = query.again {
        if let Err(resp) = load(&mut tc, again) {
            return resp;
        }
    }
    let job_id = Uuid::now_v7();
    let step = match Step::of(&req, &tc, &storage, &auth, job_id) {
        Ok(s) => s,
        Err(resp) => return resp,
    };
    // Refused before the file is read when another step is running; asked
    // again, under the lock, when the job starts.
    let ws = step.workspace_id;
    match tc.run(|conn| job::running_in(conn, ws, job_id)) {
        Ok(None) => {}
        Ok(Some(other)) => return busy(other),
        Err(e) => {
            error!(error = ?e, "failed to read running helpdesk imports");
            return errors::internal("failed to start import");
        }
    }

    let cap = req
        .app_data::<web::Data<UploadCap>>()
        .map_or_else(limits::configured_upload_cap, |c| c.0);
    let mut field = match payload.try_next().await {
        Ok(Some(field)) => field,
        _ => {
            return refused_response(Refused::new(
                "import_no_file",
                "missing file field in upload",
            ))
        }
    };
    let spooled = match spool::spool_field(&mut field, cap, None).await {
        Ok(s) => s,
        Err(e) => return refused_response(e.into()),
    };
    drop(field);
    let filename = spooled
        .filename
        .clone()
        .unwrap_or_else(|| "helpdesk.zip".to_string());
    // A zip, by its bytes and its name, as every upload is checked.
    let head = {
        use std::io::Read;
        let mut head = vec![0u8; 8192];
        let n = spooled
            .open()
            .and_then(|mut f| f.read(&mut head))
            .unwrap_or(0);
        head.truncate(n);
        head
    };
    match FileValidator::validate_file(&head, Some(&filename)) {
        Ok(mime) if mime == "application/zip" => {}
        Ok(_) => {
            return refused_response(Refused::new(
                "helpdesk_upload_not_zip",
                "Upload the export as a .zip file.",
            ))
        }
        Err(e) => return refused_response(Refused::new("helpdesk_upload_refused", e.to_string())),
    }

    // The survey holds the bundle's ids in memory: one of the process's
    // slots for memory-heavy steps, taken before the upload is kept.
    let slot = match take_slot(&req) {
        Ok(slot) => slot,
        Err(resp) => return resp,
    };
    if let Err(e) = spool::store(
        storage.0.as_ref(),
        &spooled,
        &job::upload_key(job_id),
        "application/zip",
    )
    .await
    {
        error!(error = ?e, "failed to store a helpdesk import upload");
        return errors::internal("failed to save uploaded file");
    }
    let source = JobSource {
        kind: JOB_TYPE.to_string(),
        input: query.source,
        subdomain,
        filename: stored_filename(&filename),
        size: spooled.size,
        again_of: query.again,
        survey: None,
        limits: Some(limits::JobLimits {
            upload_cap: cap,
            max_people: req
                .app_data::<web::Data<MaxPeople>>()
                .map_or_else(limits::max_people, |m| m.0),
            max_tickets: req
                .app_data::<web::Data<MaxTickets>>()
                .map_or_else(limits::max_tickets, |m| m.0),
            max_record_bytes: req
                .app_data::<web::Data<MaxRecordBytes>>()
                .map_or_else(limits::max_record_bytes, |m| m.0),
        }),
    };
    let user = auth.user_uuid;
    let options = match query.again {
        // Again: the same choices as last time, to start from.
        Some(again) => tc
            .run(|conn| repo::get(conn, again))
            .map(|j| WizardOptions::of(&j))
            .unwrap_or_default(),
        None => WizardOptions::default(),
    };
    let mut blocked_by = None;
    let created = tc.run(|conn| {
        repo::create(
            conn,
            NewImportJob {
                id: job_id,
                job_type: JOB_TYPE.to_string(),
                filename: source.filename.clone(),
                file_path: job::upload_key(job_id),
                created_by: Some(user),
                upload_of: None,
                restore_of: None,
            },
        )?;
        let started = job::begin_step(
            conn,
            job_id,
            &["parsed"],
            "checking",
            ImportJobUpdate {
                source: Some(serde_json::to_value(&source).ok()),
                options: Some(serde_json::to_value(&options).ok()),
                ..Default::default()
            },
        )?;
        match started {
            Ok(job) => Ok(job),
            // Another step started meanwhile: no job is left behind.
            Err(why) => {
                if let job::NotStarted::Busy(other) = why {
                    blocked_by = Some(other);
                }
                Err(diesel::result::Error::RollbackTransaction)
            }
        }
    });
    let job = match created {
        Ok(job) => job,
        Err(diesel::result::Error::RollbackTransaction) => {
            discard_upload(&storage, job_id).await;
            return busy(blocked_by.unwrap_or_else(Uuid::nil));
        }
        Err(e) => {
            error!(error = ?e, "failed to start a helpdesk import");
            discard_upload(&storage, job_id).await;
            return errors::internal("failed to start import");
        }
    };
    info!(id = %job_id, byte_count = source.size, kind = ?source.input, "helpdesk import uploaded");
    let step = step.started(&job);
    spawn_survey(step, source, spooled, slot);
    respond_started(&mut tc, job)
}

async fn discard_upload(storage: &ScopedStorage, job_id: Uuid) {
    if let Err(e) =
        crate::services::imports::files::remove_job_files(storage.0.as_ref(), job_id).await
    {
        warn!(error = ?e, "failed to remove an upload");
    }
}

/// Read the bundle and plan it under the default choices: what the survey
/// shows. Runs in the background, from the upload as it was spooled.
fn spawn_survey(step: Step, source: JobSource, spooled: spool::Spooled, slot: limits::StepSlot) {
    tokio::spawn(async move {
        let beat = step.beat();
        let result = survey_bundle(&step, &source, spooled.path(), beat.token()).await;
        drop(beat);
        drop(spooled);
        drop(slot);
        let (update, discard) = match result {
            Ok(view) => {
                let mut source = source;
                source.survey = Some(view);
                let update = ImportJobUpdate {
                    status: Some("parsed".to_string()),
                    source: Some(serde_json::to_value(&source).ok()),
                    error_message: Some(None),
                    ..Default::default()
                };
                (update, false)
            }
            Err(message) => {
                let update = ImportJobUpdate {
                    status: Some("failed".to_string()),
                    error_message: Some(Some(message)),
                    ..Default::default()
                };
                (update, true)
            }
        };
        step.finish(update, Vec::new(), discard).await;
    });
}

async fn survey_bundle(
    step: &Step,
    source: &JobSource,
    upload: &std::path::Path,
    cancel: tokio_util::sync::CancellationToken,
) -> Result<serde_json::Value, String> {
    let bundle = job::materialize(
        step.scoped.clone(),
        step.workspace_id,
        step.job_id,
        source,
        Some(upload),
        &cancel,
    )
    .await
    .map_err(|r| r.message)?;
    let opts = WizardOptions::default().load_options(
        step.job_id,
        step.workspace_id,
        step.actor,
        source.limits(),
        cancel,
    );
    let plan = loader::plan(&step.pool, &bundle, &opts)
        .await
        .map_err(|e| public_error(step.job_id, &e))?;
    Ok(job::plan_view(&plan))
}

fn admin_only(auth: &AuthContext) -> Option<HttpResponse> {
    (!auth.is_workspace_admin()).then(|| errors::forbidden(FORBIDDEN))
}

/// The survey, or why there is none yet.
fn survey_of<'a>(
    job: &ImportJob,
    source: &'a JobSource,
) -> Result<&'a serde_json::Value, HttpResponse> {
    source.survey.as_ref().ok_or_else(|| unsurveyed(job))
}

fn unsurveyed(job: &ImportJob) -> HttpResponse {
    if job.status == "failed" {
        conflict("The file couldn't be read as a helpdesk export. Upload it again.")
    } else {
        conflict("The file is still being read.")
    }
}

/// `GET .../helpdesk/survey`: what the upload holds.
pub async fn survey(mut tc: TenantConn, auth: AuthContext, path: web::Path<Uuid>) -> HttpResponse {
    if let Some(r) = admin_only(&auth) {
        return r;
    }
    let (job, source) = match load(&mut tc, path.into_inner()) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    match survey_of(&job, &source) {
        Ok(survey) => HttpResponse::Ok().json(serde_json::json!({
            "input": source.input,
            "filename": source.filename,
            "size": source.size,
            "again_of": source.again_of,
            "survey": survey,
        })),
        Err(resp) => resp,
    }
}

/// The latest plan: the check's, else the survey's.
fn latest_plan<'a>(job: &'a ImportJob, source: &'a JobSource) -> Option<&'a serde_json::Value> {
    job.summary
        .as_ref()
        .and_then(|s| s.get("plan"))
        .or(source.survey.as_ref())
}

/// `GET .../helpdesk/people`: the agents found and where each lands, with
/// the choices so far.
pub async fn get_people(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<Uuid>,
) -> HttpResponse {
    if let Some(r) = admin_only(&auth) {
        return r;
    }
    let (job, source) = match load(&mut tc, path.into_inner()) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let Some(plan) = latest_plan(&job, &source) else {
        return unsurveyed(&job);
    };
    let hosted = crate::middleware::workspace_context::is_hosted();
    HttpResponse::Ok().json(serde_json::json!({
        "choices": WizardOptions::of(&job).people(),
        "staff": plan.get("staff"),
        "people": plan.get("people"),
        "people_detail": plan.get("people_detail"),
        "missing_people": plan.get("missing_people"),
        "gone_people": plan.get("gone_people"),
        "can_create_agents": !hosted,
    }))
}

/// Whether the choices can still change: not while a step runs, not before
/// the survey, and not once a run has written anything (a resumed run must
/// land as the first part did).
fn editable(job: &ImportJob, source: &JobSource) -> Result<(), HttpResponse> {
    if source.survey.is_none() {
        return Err(unsurveyed(job));
    }
    match job.status.as_str() {
        "parsed" | "dry_run_done" | "failed" if job.records_committed.is_none() => Ok(()),
        "checking" | "committing" => Err(conflict("Wait for the current step to finish.")),
        _ => Err(conflict(
            "This import has written tickets already; its choices can't change. Import again to choose afresh.",
        )),
    }
}

async fn save_options(
    tc: &mut TenantConn,
    id: Uuid,
    change: impl FnOnce(WizardOptions) -> WizardOptions,
) -> HttpResponse {
    let hosted = crate::middleware::workspace_context::is_hosted();
    let saved = tc.run(|conn| {
        let job = repo::get_for_update(conn, id)?;
        let Some(source) = JobSource::of(&job) else {
            return Ok(Err(errors::bad_request("this isn't a helpdesk import")));
        };
        if let Err(resp) = editable(&job, &source) {
            return Ok(Err(resp));
        }
        let options = change(WizardOptions::of(&job));
        if let Some(why) = options.invalid(hosted) {
            return Ok(Err(errors::bad_request(why)));
        }
        // Chosen afresh: the check runs again before an import.
        let job = repo::update(
            conn,
            id,
            ImportJobUpdate {
                status: Some("parsed".to_string()),
                options: Some(serde_json::to_value(&options).ok()),
                summary: Some(None),
                ..Default::default()
            },
        )?;
        Ok(Ok(job))
    });
    match saved {
        Ok(Ok(job)) => respond(tc, job),
        Ok(Err(resp)) => resp,
        Err(e) => {
            error!(id = %id, error = ?e, "failed to save helpdesk import choices");
            errors::internal("failed to save the choices")
        }
    }
}

/// `PUT .../helpdesk/people`.
pub async fn put_people(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<Uuid>,
    body: web::Json<PeopleChoices>,
) -> HttpResponse {
    if let Some(r) = admin_only(&auth) {
        return r;
    }
    let id = path.into_inner();
    if let Err(resp) = load(&mut tc, id) {
        return resp;
    }
    let people = body.into_inner();
    save_options(&mut tc, id, |o| o.with_people(people)).await
}

/// `GET .../helpdesk/mapping`: where statuses and types land, what they can
/// land on, and the choices so far.
pub async fn get_mapping(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<Uuid>,
) -> HttpResponse {
    if let Some(r) = admin_only(&auth) {
        return r;
    }
    let (job, source) = match load(&mut tc, path.into_inner()) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let Some(plan) = latest_plan(&job, &source) else {
        return unsurveyed(&job);
    };
    let targets = tc.run(|conn| {
        let states: Vec<_> = crate::repository::workflow_states::list_all(conn)?
            .into_iter()
            .filter(|s| s.archived_at.is_none())
            .collect();
        let categories = crate::repository::categories::get_all_categories(conn)?;
        Ok((states, categories))
    });
    let (states, categories) = match targets {
        Ok(v) => v,
        Err(e) => {
            error!(error = ?e, "failed to read workflow states");
            return errors::internal("failed to read the workspace's states");
        }
    };
    HttpResponse::Ok().json(serde_json::json!({
        "choices": WizardOptions::of(&job).mapping_choices(),
        "states": plan.get("states"),
        "status_kinds": plan.get("status_kinds"),
        "types": plan.get("types"),
        "keep_numbers": plan.get("keep_numbers"),
        "numbers_reason": plan.get("numbers_reason"),
        "workflow_states": states.iter().map(|s| serde_json::json!({
            "id": s.id, "name": s.name, "category": s.category,
        })).collect::<Vec<_>>(),
        "categories": categories.iter().map(|c| serde_json::json!({
            "id": c.id, "name": c.name,
        })).collect::<Vec<_>>(),
    }))
}

/// `PUT .../helpdesk/mapping`.
pub async fn put_mapping(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<Uuid>,
    body: web::Json<MappingChoices>,
) -> HttpResponse {
    if let Some(r) = admin_only(&auth) {
        return r;
    }
    let id = path.into_inner();
    if let Err(resp) = load(&mut tc, id) {
        return resp;
    }
    let mapping = body.into_inner();
    save_options(&mut tc, id, |o| o.with_mapping(mapping)).await
}

/// Start a step on job `id` (`job::begin_step`), or the response that says
/// why it can't.
fn begin(
    tc: &mut TenantConn,
    id: Uuid,
    from: &[&str],
    to: &str,
    also: ImportJobUpdate,
) -> Result<ImportJob, HttpResponse> {
    match tc.run(|conn| job::begin_step(conn, id, from, to, also)) {
        Ok(Ok(job)) => Ok(job),
        Ok(Err(why)) => Err(conflict(why.message(from))),
        Err(e) => {
            error!(id = %id, error = ?e, "failed to start a helpdesk import step");
            Err(errors::internal("failed to start the step"))
        }
    }
}

/// `POST .../helpdesk/check`: plan under the choices and render samples, in
/// the background. `dry_run_done` when it finishes.
pub async fn check(
    mut tc: TenantConn,
    auth: AuthContext,
    storage: ScopedStorage,
    path: web::Path<Uuid>,
    req: HttpRequest,
) -> HttpResponse {
    if let Some(r) = admin_only(&auth) {
        return r;
    }
    let id = path.into_inner();
    let (job, source) = match load(&mut tc, id) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    if source.survey.is_none() {
        return unsurveyed(&job);
    }
    if job.records_committed.is_some() {
        return conflict("This import has run already. Import again to check a fresher export.");
    }
    let step = match Step::of(&req, &tc, &storage, &auth, id) {
        Ok(s) => s,
        Err(resp) => return resp,
    };
    let slot = match take_slot(&req) {
        Ok(slot) => slot,
        Err(resp) => return resp,
    };
    let job = match begin(
        &mut tc,
        id,
        &["parsed", "dry_run_done", "failed"],
        "checking",
        ImportJobUpdate::default(),
    ) {
        Ok(job) => job,
        Err(resp) => return resp,
    };
    let step = step.started(&job);
    let options = WizardOptions::of(&job);
    tokio::spawn(async move {
        let beat = step.beat();
        let result = check_bundle(&step, &source, &options, beat.token()).await;
        drop(beat);
        drop(slot);
        match result {
            Ok((plan, samples)) => {
                let update = ImportJobUpdate {
                    status: Some("dry_run_done".to_string()),
                    summary: Some(Some(serde_json::json!({ "plan": plan }))),
                    error_message: Some(None),
                    ..Default::default()
                };
                let files = vec![(job::samples_key(step.job_id), samples)];
                step.finish(update, files, false).await;
            }
            Err(message) => {
                let update = ImportJobUpdate {
                    status: Some("parsed".to_string()),
                    error_message: Some(Some(message)),
                    ..Default::default()
                };
                step.finish(update, Vec::new(), true).await;
            }
        }
    });
    respond_started(&mut tc, job)
}

/// The plan as the wizard reads it, and the sample tickets.
async fn check_bundle(
    step: &Step,
    source: &JobSource,
    options: &WizardOptions,
    cancel: tokio_util::sync::CancellationToken,
) -> Result<(serde_json::Value, serde_json::Value), String> {
    let bundle = job::materialize(
        step.scoped.clone(),
        step.workspace_id,
        step.job_id,
        source,
        None,
        &cancel,
    )
    .await
    .map_err(|r| r.message)?;
    let opts = options.load_options(
        step.job_id,
        step.workspace_id,
        step.actor,
        source.limits(),
        cancel,
    );
    let plan = loader::plan(&step.pool, &bundle, &opts)
        .await
        .map_err(|e| public_error(step.job_id, &e))?;
    let samples = loader::sample(&step.pool, &bundle, &opts, job::SAMPLE_TICKETS)
        .await
        .map_err(|e| public_error(step.job_id, &e))?;
    Ok((job::plan_view(&plan), serde_json::Value::Array(samples)))
}

/// `GET .../helpdesk/plan`: the check's plan.
pub async fn plan(mut tc: TenantConn, auth: AuthContext, path: web::Path<Uuid>) -> HttpResponse {
    if let Some(r) = admin_only(&auth) {
        return r;
    }
    let (job, _) = match load(&mut tc, path.into_inner()) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    match job.summary.as_ref().and_then(|s| s.get("plan")) {
        Some(plan) => HttpResponse::Ok().json(plan),
        None => conflict("Check the import first."),
    }
}

/// `GET .../helpdesk/samples`: tickets as the ticket API returns them.
pub async fn samples(
    mut tc: TenantConn,
    auth: AuthContext,
    storage: ScopedStorage,
    path: web::Path<Uuid>,
) -> HttpResponse {
    if let Some(r) = admin_only(&auth) {
        return r;
    }
    let id = path.into_inner();
    let (job, _) = match load(&mut tc, id) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    if job.summary.as_ref().and_then(|s| s.get("plan")).is_none() {
        return conflict("Check the import first.");
    }
    let tickets = get_json(storage.0.as_ref(), &job::samples_key(id))
        .await
        .unwrap_or_else(|| serde_json::json!([]));
    HttpResponse::Ok().json(serde_json::json!({ "tickets": tickets }))
}

/// `POST .../helpdesk/run`: the import, in the background. Also carries on
/// a run that failed or stopped.
pub async fn run(
    mut tc: TenantConn,
    auth: AuthContext,
    storage: ScopedStorage,
    path: web::Path<Uuid>,
    req: HttpRequest,
) -> HttpResponse {
    if let Some(r) = admin_only(&auth) {
        return r;
    }
    let id = path.into_inner();
    let (job, source) = match load(&mut tc, id) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let Some(plan) = job.summary.as_ref().and_then(|s| s.get("plan")).cloned() else {
        return conflict("Check the import first.");
    };
    if let Some(why) = plan.get("refused").and_then(|r| r.as_str()) {
        return conflict(why.to_string());
    }
    if job.removed_at.is_some() {
        return conflict("This import was removed. Import again to bring it back.");
    }
    let step = match Step::of(&req, &tc, &storage, &auth, id) {
        Ok(s) => s,
        Err(resp) => return resp,
    };
    let slot = match take_slot(&req) {
        Ok(slot) => slot,
        Err(resp) => return resp,
    };
    let job = match begin(
        &mut tc,
        id,
        &["dry_run_done", "failed"],
        "committing",
        ImportJobUpdate::default(),
    ) {
        Ok(job) => job,
        Err(resp) => return resp,
    };
    let step = step.started(&job);
    let options = WizardOptions::of(&job);
    tokio::spawn(async move {
        let beat = step.beat();
        let report = run_bundle(&step, &source, &options, beat.token()).await;
        drop(beat);
        drop(slot);
        finish_run(&step, plan, report).await;
        // Whatever landed is searchable, even after a failure.
        let ws = step.workspace_id;
        if let Err(e) =
            crate::services::imports::documentation::background::db(&step.tc, move |c| {
                crate::repository::search_reindex::request(c, ws).map(|_| ())
            })
            .await
        {
            warn!(id = %step.job_id, error = ?e, "couldn't ask for a search reindex");
        }
    });
    respond_started(&mut tc, job)
}

type RunResult = Result<loader::LoadReport, (Box<loader::LoadReport>, String)>;

async fn run_bundle(
    step: &Step,
    source: &JobSource,
    options: &WizardOptions,
    cancel: tokio_util::sync::CancellationToken,
) -> RunResult {
    let bundle = job::materialize(
        step.scoped.clone(),
        step.workspace_id,
        step.job_id,
        source,
        None,
        &cancel,
    )
    .await
    .map_err(|r| (Box::default(), r.message))?;
    // An export's files are fetched now that the admin has confirmed the
    // import, within the import's budget.
    if source.input == Input::Zendesk {
        let budget = limits::file_budget(source.limits().upload_cap);
        // The disk the files may take, reserved beside every other unpack
        // and download in this process.
        let need = job::pending_file_bytes(&bundle).min(budget);
        let _room =
            limits::reserve(bundle.root(), need).map_err(|r| (Box::default(), r.message))?;
        let zd = job::zendesk_source(source)
            .map_err(|r| (Box::default(), r.message))?
            .fetching_files()
            .with_file_budget(need);
        if let Err(e) = job::fetch_files(&zd, &bundle, &cancel).await {
            let e = match e {
                crate::services::imports::helpdesk::source::SourceError::Cancelled => {
                    loader::LoadError::Cancelled
                }
                other => loader::LoadError::Refused({
                    warn!(id = %step.job_id, error = %other, "a Zendesk import's files couldn't be fetched");
                    "The export's files couldn't be fetched. Run the import again to try them again."
                        .to_string()
                }),
            };
            return Err((Box::default(), public_error(step.job_id, &e)));
        }
    }
    let opts = options.load_options(
        step.job_id,
        step.workspace_id,
        step.actor,
        source.limits(),
        cancel,
    );
    loader::load(&step.pool, step.base.clone(), &bundle, &opts, &|_| {})
        .await
        .map_err(|f| {
            let message = public_error(step.job_id, &f.error);
            (f.report, message)
        })
}

/// Record how the run ended: the report beside the job, the plan kept on
/// it, `done` or `failed`. The unpacked copy goes either way (the stored
/// upload rebuilds it for a run again), and the upload goes once the
/// import is done.
async fn finish_run(step: &Step, plan: serde_json::Value, result: RunResult) {
    let (report, error) = match &result {
        Ok(r) => (r, None),
        Err((r, e)) => (r.as_ref(), Some(e.as_str())),
    };
    let view = job::report_view(report, error);
    let counts = serde_json::json!({
        "tickets_written": report.tickets_written,
        "tickets_updated": report.tickets_updated,
        "tickets_skipped": report.tickets_skipped,
        "tickets_failed": report.tickets_failed.len(),
        "comments_written": report.comments_written,
        "attachments_written": report.attachments_written,
        "people": report.people,
    });
    let finished = step
        .finish(
            ImportJobUpdate {
                status: Some(if error.is_some() { "failed" } else { "done" }.to_string()),
                summary: Some(Some(serde_json::json!({ "plan": plan, "report": counts }))),
                error_message: Some(error.map(str::to_string)),
                completed_at: Some(Some(chrono::Utc::now())),
                ..Default::default()
            },
            vec![(report_key(step.job_id), view)],
            true,
        )
        .await;
    // An overtaken run leaves the upload to the step that overtook it.
    if finished && result.is_ok() {
        if let Err(e) = step.scoped.delete_file(&job::upload_key(step.job_id)).await {
            warn!(id = %step.job_id, error = ?e, "couldn't delete a finished import's upload");
        }
    }
}

fn report_key(job_id: Uuid) -> String {
    format!("imports/{job_id}/report.json")
}

/// `GET .../helpdesk/report`: what the run did. `?format=text` for the
/// plain report.
pub async fn report(
    mut tc: TenantConn,
    auth: AuthContext,
    storage: ScopedStorage,
    path: web::Path<Uuid>,
    req: HttpRequest,
) -> HttpResponse {
    if let Some(r) = admin_only(&auth) {
        return r;
    }
    let id = path.into_inner();
    let (job, _) = match load(&mut tc, id) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    if !matches!(job.status.as_str(), "done" | "failed") || job.records_committed.is_none() {
        return conflict("The import hasn't run yet.");
    }
    let Some(view) = get_json(storage.0.as_ref(), &report_key(id)).await else {
        return errors::gone("The report's details were cleared with the import's files.");
    };
    if req.query_string().contains("format=text") {
        let text = view
            .get("text")
            .and_then(|t| t.as_str())
            .unwrap_or_default()
            .to_string();
        return HttpResponse::Ok()
            .content_type("text/plain; charset=utf-8")
            .body(text);
    }
    HttpResponse::Ok().json(view)
}

/// `GET .../helpdesk/remove`: what removing would delete and keep.
pub async fn removal_preview(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<Uuid>,
) -> HttpResponse {
    if let Some(r) = admin_only(&auth) {
        return r;
    }
    let id = path.into_inner();
    let (job, _) = match load(&mut tc, id) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let refusal = remove::refusal(&job, chrono::Utc::now());
    let ws = job.workspace_id;
    match tc.run(|conn| remove::plan(conn, ws, id)) {
        Ok(plan) => HttpResponse::Ok().json(serde_json::json!({
            "removable": plan.removable,
            "kept": plan.kept,
            "refused": refusal,
            "closes_at": job.completed_at.map(crate::services::imports::remove::window_closes_at),
        })),
        Err(e) => {
            error!(id = %id, error = ?e, "failed to plan a helpdesk import removal");
            errors::internal("failed to read what the import wrote")
        }
    }
}

/// Tickets one removal batch deletes, each batch one transaction.
const REMOVE_BATCH: i64 = 100;

/// `POST .../helpdesk/remove`: delete the import's untouched tickets, once,
/// in the background and in batches (`removing`, then back to the job's
/// `done` with `remove_result`). Refused while another helpdesk step in
/// the workspace runs, such as an import again of the same tickets.
pub async fn remove_import(
    mut tc: TenantConn,
    auth: AuthContext,
    storage: ScopedStorage,
    search: web::Data<Arc<SearchService>>,
    path: web::Path<Uuid>,
    req: HttpRequest,
) -> HttpResponse {
    if let Some(r) = admin_only(&auth) {
        return r;
    }
    let id = path.into_inner();
    let (job, _) = match load(&mut tc, id) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    if let Some(why) = remove::refusal(&job, chrono::Utc::now()) {
        return conflict(why);
    }
    let step = match Step::of(&req, &tc, &storage, &auth, id) {
        Ok(s) => s,
        Err(resp) => return resp,
    };
    // Back to the status it had once the removal finishes.
    let back: &'static str = if job.status == "failed" {
        "failed"
    } else {
        "done"
    };
    let job = match begin(
        &mut tc,
        id,
        &["done", "failed"],
        "removing",
        ImportJobUpdate {
            remove_result: Some(Some(
                serde_json::json!({ "deleted": 0, "running": true, "back": back }),
            )),
            ..Default::default()
        },
    ) {
        Ok(job) => job,
        Err(resp) => return resp,
    };
    let step = step.started(&job);
    let search = search.get_ref().clone();
    let user = auth.user_uuid;
    tokio::spawn(async move {
        let beat = step.beat();
        let token = beat.token();
        let mut total = remove::Removed::default();
        let mut after = 0;
        let mut failed = None;
        loop {
            if token.is_cancelled() {
                failed = Some(job::CANCELLED.to_string());
                break;
            }
            let (ws, id) = (step.workspace_id, step.job_id);
            let batch =
                crate::services::imports::documentation::background::db(&step.tc, move |c| {
                    // Undoing an import is as quiet as the import was.
                    crate::sync::session::as_import(c, id, |c| {
                        remove::remove_batch(c, ws, id, after, REMOVE_BATCH)
                    })
                })
                .await;
            let batch = match batch {
                Ok(b) => b,
                Err(e) => {
                    error!(id = %step.job_id, error = ?e, "a helpdesk import removal batch failed");
                    failed = Some(FAILED_HERE.to_string());
                    break;
                }
            };
            for (ticket, deleted) in batch.removed.cleanup {
                crate::repository::tickets::spawn_delete_cleanup(
                    deleted,
                    ticket,
                    step.scoped.clone(),
                    Some(&search),
                );
            }
            total.deleted += batch.removed.deleted;
            total
                .deleted_ticket_ids
                .extend(batch.removed.deleted_ticket_ids);
            total.kept.extend(batch.removed.kept);
            let Some(next) = batch.last_number else {
                break;
            };
            after = next;
            step.record(ImportJobUpdate {
                remove_result: Some(Some(serde_json::json!({
                    "deleted": total.deleted, "running": true, "back": back,
                }))),
                ..Default::default()
            })
            .await;
        }
        drop(beat);
        let value = serde_json::to_value(&total).unwrap_or_default();
        let (id, step_id, error) = (step.job_id, step.step_id, failed);
        let finished =
            crate::services::imports::documentation::background::db(&step.tc, move |c| {
                let Some(_) = repo::update_if_step(
                    c,
                    id,
                    step_id,
                    ImportJobUpdate {
                        status: Some(back.to_string()),
                        error_message: Some(error.clone()),
                        step_id: Some(None),
                        ..Default::default()
                    },
                )?
                else {
                    return Ok(());
                };
                // A removal that stopped part way is recorded as it went, and
                // can be run again for the rest.
                if error.is_none() {
                    repo::record_removal(c, id, user, value)?;
                } else {
                    repo::update(
                        c,
                        id,
                        ImportJobUpdate {
                            remove_result: Some(Some(value)),
                            ..Default::default()
                        },
                    )?;
                }
                Ok(())
            })
            .await;
        if let Err(e) = finished {
            error!(id = %step.job_id, error = ?e, "failed to record a helpdesk import removal");
        }
        info!(id = %step.job_id, count = total.deleted, total = total.deleted + total.kept.len() as u64, "removed a helpdesk import");
    });
    respond_started(&mut tc, job)
}

/// `POST .../helpdesk/cancel`: stop the job's running step. The step stops
/// at its next ticket, file or batch; the job says what it left.
pub async fn cancel(mut tc: TenantConn, auth: AuthContext, path: web::Path<Uuid>) -> HttpResponse {
    if let Some(r) = admin_only(&auth) {
        return r;
    }
    let id = path.into_inner();
    let (job, _) = match load(&mut tc, id) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    // The copy goes under the job's row lock, before a later step can
    // start and unpack its own.
    let cancelled = tc.run(|conn| {
        let cancelled = job::cancel(conn, id)?;
        if cancelled.as_ref().is_some_and(|(c, _)| c.status != "done") {
            workdir::discard(job.workspace_id, id);
        }
        Ok(cancelled)
    });
    match cancelled {
        Ok(Some((cancelled, step))) => {
            job::cancel_running(step);
            info!(id = %id, status = %cancelled.status, "helpdesk import step cancelled");
            respond(&mut tc, cancelled)
        }
        Ok(None) => conflict("Nothing is running on this import."),
        Err(e) => {
            error!(id = %id, error = ?e, "failed to cancel a helpdesk import step");
            errors::internal("failed to cancel")
        }
    }
}
