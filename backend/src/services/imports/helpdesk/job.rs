//! The helpdesk import as a job an admin steps through (the wizard), on one
//! `import_jobs` row of type `helpdesk` from upload to Done:
//!
//! 1. Upload streams the file to `imports/{job}/upload.zip` under the
//!    deployment's cap ([`super::limits`]) and starts the survey: the bundle
//!    is unpacked (or a Zendesk export read into one) and planned with the
//!    default choices. The job waits in `parsed` with the survey on its
//!    `source`.
//! 2. People and Mapping store the admin's choices on `options`
//!    ([`WizardOptions`]); a change sends the job back to `parsed`.
//! 3. The check plans again under those choices and renders sample tickets
//!    through the real write path, rolled back ([`super::loader::sample`]).
//!    `dry_run_done`, with the plan on `summary`.
//! 4. The run is the loader's, adopting this job's row: `committing`, then
//!    `done` or `failed`. A failed or stopped run is run again and resumes
//!    from the id map.
//!
//! The bundle is a directory on the server's disk ([`super::workdir`]),
//! rebuilt from the stored upload whenever a step finds it missing
//! ([`materialize`]), so any instance can run any step.
//!
//! A workspace runs one helpdesk step at a time (survey, check, run or
//! removal): every step starts through [`begin_step`]. A running step marks
//! its job alive every [`BEAT`] ([`StepBeat`]); a cancel moves the job on,
//! and the step's next beat, or at once on the instance running it
//! ([`cancel_running`]), cancels its token. A step records how it ended only
//! while its job is still in its status, so a cancel or a stall recovery is
//! never overwritten. One silent for [`STALLED_AFTER`] died with its process
//! and is put back ([`settle`]).

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use super::bundle::{self, Bundle};
use super::loader::{self, LoadOptions, Mapping, NumberPolicy};
use super::{limits, workdir};
use crate::db::DbConnection;
use crate::models::{ImportJob, ImportJobUpdate};
use crate::repository::imports as repo;
use crate::services::imports::refusal::Refused;
use crate::services::upload_intake::spool;
use crate::services::uploaded_archive::SafeArchive;
use crate::utils::storage::Storage;

pub const JOB_TYPE: &str = loader::JOB_TYPE;

/// Tickets the check renders for Review.
pub const SAMPLE_TICKETS: usize = 5;

/// A background step silent this long died with its process.
pub const STALLED_AFTER: Duration = Duration::from_secs(5 * 60);

/// How often a running step marks its job alive and looks for a cancel.
pub const BEAT: Duration = Duration::from_secs(10);

/// The upload as stored.
pub fn upload_key(job_id: Uuid) -> String {
    format!("imports/{job_id}/upload.zip")
}

/// The sample tickets the check rendered.
pub fn samples_key(job_id: Uuid) -> String {
    format!("imports/{job_id}/samples.json")
}

/// What the upload is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Input {
    /// A bundle zip: the bundle directory's files, zipped (an export
    /// script's output, or a connector's).
    Bundle,
    /// A Zendesk account's JSON data export.
    Zendesk,
}

/// The job's `source`: what was uploaded, and what it holds.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobSource {
    /// Always [`JOB_TYPE`], so a reader of any import job can tell.
    pub kind: String,
    pub input: Input,
    /// The Zendesk subdomain an export came from; a bundle's manifest names
    /// its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subdomain: Option<String>,
    pub filename: String,
    pub size: u64,
    /// The job this one brings new activity across for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub again_of: Option<Uuid>,
    /// The plan under the default choices: what the bundle holds, as the
    /// survey shows it. None until the survey finishes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub survey: Option<serde_json::Value>,
    /// The bounds the job was uploaded under, which every step of it keeps.
    /// None for a job uploaded before they were recorded: the configured
    /// ones.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits: Option<limits::JobLimits>,
}

impl JobSource {
    pub fn limits(&self) -> limits::JobLimits {
        self.limits.unwrap_or_else(limits::JobLimits::configured)
    }
}

impl JobSource {
    pub fn of(job: &ImportJob) -> Option<Self> {
        let source: Self = serde_json::from_value(job.source.clone()?).ok()?;
        (source.kind == JOB_TYPE).then_some(source)
    }
}

/// How tickets are numbered.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Numbers {
    /// The source's numbers when the workspace has room, else after
    /// existing tickets.
    #[default]
    Auto,
    Keep,
    After,
}

impl From<Numbers> for NumberPolicy {
    fn from(n: Numbers) -> Self {
        match n {
            Numbers::Auto => NumberPolicy::Auto,
            Numbers::Keep => NumberPolicy::Keep,
            Numbers::After => NumberPolicy::AfterExisting,
        }
    }
}

/// What the admin chose at People and Mapping: the job's `options`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WizardOptions {
    /// People: source staff address to the address of a member here.
    pub agent_map: BTreeMap<String, String>,
    /// People: create unmatched active source staff as agents. Self-hosted
    /// only; on hosted, seats come from the account.
    pub create_agents: bool,
    /// People: write although the tickets name people the bundle lacks.
    pub allow_missing_people: bool,
    /// Mapping: numbering.
    pub numbers: Numbers,
    /// Mapping: states and request types.
    pub mapping: Mapping,
}

/// People's half of [`WizardOptions`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PeopleChoices {
    pub agent_map: BTreeMap<String, String>,
    pub create_agents: bool,
    pub allow_missing_people: bool,
}

/// Mapping's half of [`WizardOptions`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MappingChoices {
    pub numbers: Numbers,
    /// A kind of source status to a workflow state here.
    pub states: BTreeMap<bundle::StatusKind, i32>,
    /// A source type to a request type here, or `null` to keep it a tag.
    pub types: BTreeMap<String, Option<i32>>,
}

impl WizardOptions {
    pub fn of(job: &ImportJob) -> Self {
        job.options
            .clone()
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default()
    }

    pub fn people(&self) -> PeopleChoices {
        PeopleChoices {
            agent_map: self.agent_map.clone(),
            create_agents: self.create_agents,
            allow_missing_people: self.allow_missing_people,
        }
    }

    pub fn mapping_choices(&self) -> MappingChoices {
        MappingChoices {
            numbers: self.numbers,
            states: self.mapping.states.clone(),
            types: self.mapping.types.clone(),
        }
    }

    pub fn with_people(mut self, p: PeopleChoices) -> Self {
        self.agent_map = p
            .agent_map
            .into_iter()
            .map(|(from, to)| (from.trim().to_lowercase(), to.trim().to_lowercase()))
            .filter(|(from, to)| !from.is_empty() && !to.is_empty())
            .collect();
        self.create_agents = p.create_agents;
        self.allow_missing_people = p.allow_missing_people;
        self
    }

    pub fn with_mapping(mut self, m: MappingChoices) -> Self {
        self.numbers = m.numbers;
        self.mapping = Mapping {
            states: m.states,
            types: m.types,
        };
        self
    }

    /// Why these choices can't be used here, if they can't.
    pub fn invalid(&self, hosted: bool) -> Option<String> {
        if hosted && self.create_agents {
            return Some(
                "On Nosdesk Cloud staff come from your seats: map each agent to a member instead."
                    .to_string(),
            );
        }
        None
    }

    /// The loader's options for a run of `job_id` by `actor`, within the
    /// job's bounds.
    pub fn load_options(
        &self,
        job_id: Uuid,
        workspace_id: i32,
        actor: Uuid,
        limits: limits::JobLimits,
        cancel: CancellationToken,
    ) -> LoadOptions {
        LoadOptions {
            job_id,
            workspace_id,
            actor,
            numbers: self.numbers.into(),
            agent_map: self.agent_map.clone().into_iter().collect(),
            create_agents: self.create_agents,
            allow_missing_people: self.allow_missing_people,
            batch_size: loader::DEFAULT_BATCH,
            people_batch_size: loader::PEOPLE_BATCH,
            cancel,
            adopt_job: true,
            mapping: self.mapping.clone(),
            limits,
        }
    }
}

/// Why a bundle file couldn't be read: the bound it reached, else as
/// [`unreadable`].
fn bundle_error(e: std::io::Error) -> Refused {
    match bundle::bound_of(&e) {
        Some(b) => Refused::new("helpdesk_bundle_too_large", b.to_string()),
        None => unreadable(e),
    }
}

/// Why a file couldn't be read, for the admin: the detail goes to the log,
/// never a path or an internal error.
fn unreadable(e: impl std::fmt::Display) -> Refused {
    tracing::warn!(error = %e, "a helpdesk import upload couldn't be read");
    Refused::new(
        "helpdesk_bundle_unreadable",
        "The file can't be read as a helpdesk export.",
    )
}

/// The job's bundle, ready to plan or load: the unpacked copy, or a new one
/// built from `upload` (the upload as it was spooled, for the survey) or
/// the stored upload. Built beside its final place and moved in whole, so a
/// bundle that is there is complete, and made owner-only.
pub async fn materialize(
    storage: Arc<dyn Storage>,
    workspace_id: i32,
    job_id: Uuid,
    source: &JobSource,
    upload: Option<&Path>,
    cancel: &CancellationToken,
) -> Result<Bundle, Refused> {
    let dir = workdir::dir(workspace_id, job_id);
    // Every read of the bundle stops at the job's record bound.
    let record_bytes = source.limits().max_record_bytes;
    if dir.join(bundle::MANIFEST).is_file() {
        let found = Bundle::open(&dir).with_record_bytes(record_bytes);
        if found.read_manifest().is_ok() {
            return Ok(found);
        }
    }
    let partial = workdir::partial(workspace_id, job_id).map_err(unreadable)?;
    let result = async {
        let built = Bundle::create(&partial)
            .map_err(unreadable)?
            .with_record_bytes(record_bytes);
        // The survey reads the upload where it was spooled; a later step
        // fetches it back from storage.
        let fetched;
        let zip: PathBuf = match upload {
            Some(path) => path.to_path_buf(),
            None => {
                fetched = spool::fetch(storage.as_ref(), &upload_key(job_id), None)
                    .await
                    .map_err(|e| {
                        tracing::warn!(id = %job_id, error = ?e, "a helpdesk import upload is missing");
                        Refused::new(
                            "helpdesk_upload_missing",
                            "The uploaded file is no longer kept. Upload it again.",
                        )
                    })?;
                fetched.path().to_path_buf()
            }
        };
        let bounds = source.limits();
        let (z, room, input) = (zip.clone(), partial.clone(), source.input);
        let reservation =
            tokio::task::spawn_blocking(move || reserve_unpack(&z, &room, bounds.upload_cap, input))
                .await
                .map_err(unreadable)??;
        fill(source, &zip, &built, bounds, reservation.bytes(), cancel).await?;
        drop(reservation);
        built.read_manifest().map_err(bundle_error)?;
        workdir::secure(&partial).map_err(unreadable)?;
        Ok::<_, Refused>(())
    }
    .await;
    if let Err(e) = result {
        let _ = std::fs::remove_dir_all(&partial);
        return Err(e);
    }
    match std::fs::rename(&partial, &dir) {
        Ok(()) => {}
        // Another step built it first: theirs is as good.
        Err(_) if dir.join(bundle::MANIFEST).is_file() => {
            let _ = std::fs::remove_dir_all(&partial);
        }
        Err(e) => {
            let _ = std::fs::remove_dir_all(&partial);
            return Err(unreadable(e));
        }
    }
    Ok(Bundle::open(&dir).with_record_bytes(record_bytes))
}

/// Reserve the disk unpacking the zip needs, or refuse: what its headers
/// declare, never less than the zip itself and never more than the budget.
/// The unpack then reads no more than was reserved, whatever the headers
/// said. An export is read into a bundle through one temporary copy of an
/// entry at a time, so it reserves twice as much.
fn reserve_unpack(
    zip: &Path,
    into: &Path,
    cap: u64,
    input: Input,
) -> Result<limits::Reservation, Refused> {
    let file = std::fs::File::open(zip).map_err(unreadable)?;
    let size = file.metadata().map_err(unreadable)?.len();
    let archive = SafeArchive::open(file, &limits::archive_options(cap))?;
    let declared: u64 = archive.entries().iter().map(|e| e.declared_size).sum();
    let unpacked = declared.max(size).min(limits::unpack_budget(cap));
    let need = match input {
        Input::Bundle => unpacked,
        Input::Zendesk => unpacked.saturating_mul(2),
    };
    limits::reserve(into, need)
}

async fn fill(
    source: &JobSource,
    zip: &Path,
    into: &Bundle,
    bounds: limits::JobLimits,
    reserved: u64,
    cancel: &CancellationToken,
) -> Result<(), Refused> {
    match source.input {
        Input::Bundle => {
            let file = std::fs::File::open(zip).map_err(unreadable)?;
            let (root, token) = (into.clone(), cancel.clone());
            let options = limits::archive_options_within(bounds.upload_cap, reserved);
            tokio::task::spawn_blocking(move || unpack(file, &root, &options, &token))
                .await
                .map_err(unreadable)?
        }
        Input::Zendesk => {
            let zd = zendesk_source(source)?.with_limits(bounds, reserved / 2);
            super::zendesk::read_export(
                &zd,
                &[zip.to_path_buf()],
                into,
                &|_: &super::source::FetchProgress| {},
                cancel.clone(),
            )
            .await
            .map(|_| ())
            .map_err(|e| match e {
                super::source::SourceError::Cancelled => cancelled(),
                super::source::SourceError::TooMany(max) => limits::too_many_people(max),
                super::source::SourceError::TooManyTickets(max) => limits::too_many_tickets(max),
                super::source::SourceError::Protocol(why) => {
                    tracing::warn!(error = %why, "a Zendesk export couldn't be read");
                    Refused::new(
                        "helpdesk_bundle_unreadable",
                        "The file can't be read as a Zendesk export.",
                    )
                }
                other => unreadable(other),
            })
        }
    }
}

/// The Zendesk source an export job reads through: the export's account,
/// no API fill, and attachments left for the run to fetch
/// ([`super::zendesk::ZendeskSource::deferring_files`]).
pub fn zendesk_source(source: &JobSource) -> Result<super::zendesk::ZendeskSource, Refused> {
    let subdomain = source.subdomain.as_deref().unwrap_or_default();
    Ok(super::zendesk::ZendeskSource::for_export(subdomain)
        .map_err(|_| {
            Refused::new(
                "helpdesk_zendesk_subdomain",
                "That isn't a Zendesk subdomain.",
            )
        })?
        .without_api_fill()
        .deferring_files())
}

/// The bytes the attachments a run would still fetch come to: each one's
/// size where the source said it, the per-file cap where it didn't.
pub fn pending_file_bytes(bundle: &Bundle) -> u64 {
    let per_file = super::zendesk::MAX_ATTACHMENT_BYTES;
    let Ok(tickets) = bundle.tickets() else {
        return 0;
    };
    tickets
        .filter_map(Result::ok)
        .flat_map(|t| t.comments.into_iter().flat_map(|c| c.attachments))
        .filter(bundle::Attachment::retryable)
        .map(|a| a.size.unwrap_or(per_file).min(per_file))
        .fold(0u64, u64::saturating_add)
}

/// How long a run waits for another holder of the bundle's lock (a fetch
/// on another instance) before it gives up.
pub const BUNDLE_LOCK_WAIT: Duration = Duration::from_secs(60);

/// Fetch what the export left for the run, waiting out another holder of
/// the bundle's lock rather than going on without the files.
pub async fn fetch_files(
    source: &super::zendesk::ZendeskSource,
    bundle: &Bundle,
    cancel: &CancellationToken,
) -> Result<(), super::source::SourceError> {
    use super::zendesk::Retried;
    let deadline = tokio::time::Instant::now() + BUNDLE_LOCK_WAIT;
    loop {
        match source.retry_missing_files(bundle, cancel.clone()).await? {
            Retried::Busy if tokio::time::Instant::now() < deadline => {
                tokio::select! {
                    _ = tokio::time::sleep(Duration::from_secs(2)) => {}
                    _ = cancel.cancelled() => return Err(super::source::SourceError::Cancelled),
                }
            }
            Retried::Busy => {
                return Err(super::source::SourceError::Protocol(
                    "the export's files are being fetched by another run".to_string(),
                ))
            }
            _ => return Ok(()),
        }
    }
}

fn cancelled() -> Refused {
    Refused::new("helpdesk_import_cancelled", CANCELLED)
}

/// What a cancelled step leaves.
pub const CANCELLED: &str = "Cancelled.";

/// The names a bundle zip holds, beside `files/`.
const BUNDLE_FILES: [&str; 4] = [
    bundle::MANIFEST,
    bundle::PEOPLE,
    bundle::ORGANIZATIONS,
    bundle::TICKETS,
];

/// Whether `name` is an attachment file name a bundle writes
/// (`bundle::Bundle::file_path`): letters, digits, `-` and `_`.
fn is_file_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Copy a bundle zip's files into `into`, under the limits for `cap`. The
/// zip may hold the bundle at its top or inside one folder (a zipped
/// directory). Anything else in it is left out. Every file is created new
/// and owner-only: nothing in the zip can replace or point at another.
pub fn unpack(
    file: std::fs::File,
    into: &Bundle,
    options: &crate::services::uploaded_archive::ArchiveOptions,
    cancel: &CancellationToken,
) -> Result<(), Refused> {
    let mut archive = SafeArchive::open(file, options)?;
    let keys: Vec<String> = archive.entries().iter().map(|e| e.key.clone()).collect();
    let manifest = keys
        .iter()
        .filter(|k| k.rsplit('/').next() == Some(bundle::MANIFEST))
        .min_by_key(|k| k.len())
        .ok_or_else(|| {
            Refused::new(
                "helpdesk_bundle_no_manifest",
                "The zip has no manifest.json: it isn't a helpdesk bundle.",
            )
        })?;
    let prefix = manifest[..manifest.len() - bundle::MANIFEST.len()].to_string();
    for key in keys {
        if cancel.is_cancelled() {
            return Err(cancelled());
        }
        let Some(rest) = key.strip_prefix(&prefix) else {
            continue;
        };
        let target = if BUNDLE_FILES.contains(&rest) {
            into.root().join(rest)
        } else if let Some(name) = rest.strip_prefix("files/").filter(|n| is_file_name(n)) {
            into.root().join(bundle::FILES).join(name)
        } else {
            continue;
        };
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut out = options.open(&target).map_err(unreadable)?;
        archive.copy_to(&key, u64::MAX, &mut out)?;
    }
    Ok(())
}

/// A JSON value of `T`, or null.
pub fn json<T: Serialize>(value: &T) -> serde_json::Value {
    serde_json::to_value(value).unwrap_or(serde_json::Value::Null)
}

/// The plan as the wizard reads it: the loader's plan, and the text the
/// CLI prints for it.
pub fn plan_view(plan: &loader::Plan) -> serde_json::Value {
    let mut v = json(plan);
    if let Some(o) = v.as_object_mut() {
        o.insert("text".into(), super::report::render_plan(plan).into());
    }
    v
}

/// The report as the wizard reads it.
pub fn report_view(report: &loader::LoadReport, error: Option<&str>) -> serde_json::Value {
    let mut text = super::report::render_report(report);
    if let Some(e) = error {
        text.push_str(&format!("\nThe run stopped: {e}\n"));
    }
    let mut v = json(report);
    if let Some(o) = v.as_object_mut() {
        o.insert("text".into(), text.into());
        o.insert("error".into(), error.into());
    }
    v
}

/// Whether the job's background step has gone silent.
pub fn stalled(job: &ImportJob, now: chrono::DateTime<chrono::Utc>) -> bool {
    job.job_type == JOB_TYPE
        && JobSource::of(job).is_some()
        && repo::HELPDESK_RUNNING.contains(&job.status.as_str())
        && now - job.updated_at
            > chrono::Duration::from_std(STALLED_AFTER).unwrap_or(chrono::Duration::minutes(5))
}

/// What a stalled survey or check leaves.
pub const CHECK_STOPPED: &str = "The check stopped before it finished. Check again.";

/// What a stalled run leaves. Nothing it wrote is lost or written twice:
/// the id map carries on from where it stopped.
pub const RUN_STOPPED: &str =
    "The import stopped before it finished. Run it again to carry on from where it stopped.";

/// What a stalled removal leaves. What it removed is gone; removing again
/// carries on with the rest.
pub const REMOVE_STOPPED: &str =
    "The removal stopped before it finished. Remove again to carry on with the rest.";

/// What a step that stops (stalled or cancelled) leaves on its job: where
/// the job goes and why, with the step's id cleared. A run that wrote
/// tickets counts as having run, so Remove is open for it; a removal goes
/// back to the status it started from, no longer running.
fn stopped(job: &ImportJob, why: &'static str) -> ImportJobUpdate {
    let surveyed = JobSource::of(job).is_some_and(|s| s.survey.is_some());
    let mut update = ImportJobUpdate {
        error_message: Some(Some(why.to_string())),
        step_id: Some(None),
        ..Default::default()
    };
    let status = match job.status.as_str() {
        "checking" if surveyed => "parsed",
        "checking" => "failed",
        "removing" => {
            let mut result = job
                .remove_result
                .clone()
                .unwrap_or_else(|| serde_json::json!({}));
            let back: &'static str =
                if result.get("back").and_then(|b| b.as_str()) == Some("failed") {
                    "failed"
                } else {
                    "done"
                };
            if let Some(o) = result.as_object_mut() {
                o.insert("running".into(), false.into());
            }
            update.remove_result = Some(Some(result));
            back
        }
        _ => {
            if job.records_committed.is_some_and(|n| n > 0) && job.completed_at.is_none() {
                update.completed_at = Some(Some(chrono::Utc::now()));
            }
            "failed"
        }
    };
    update.status = Some(status.to_string());
    update
}

/// Put a stalled job back, under its row lock, in the caller's transaction.
pub fn settle(conn: &mut DbConnection, id: Uuid) -> diesel::QueryResult<()> {
    let job = repo::get_for_update(conn, id)?;
    if !stalled(&job, chrono::Utc::now()) {
        return Ok(());
    }
    let why = match job.status.as_str() {
        "checking" => CHECK_STOPPED,
        "removing" => REMOVE_STOPPED,
        _ => RUN_STOPPED,
    };
    repo::update(conn, id, stopped(&job, why))?;
    tracing::warn!(id = %id, status = %job.status, "stalled helpdesk import put back");
    Ok(())
}

/// Put back every stalled helpdesk step in `workspace_id`, in the caller's
/// transaction: a step whose process died must not hold the workspace.
pub fn settle_stale_in(conn: &mut DbConnection, workspace_id: i32) -> diesel::QueryResult<()> {
    let cutoff = chrono::Utc::now()
        - chrono::Duration::from_std(STALLED_AFTER).unwrap_or(chrono::Duration::minutes(5));
    for id in repo::stale_helpdesk_jobs(conn, Some(workspace_id), cutoff)? {
        settle(conn, id)?;
    }
    Ok(())
}

/// [`settle_stale_in`] for every workspace, from the scheduler.
pub fn settle_all_stale(pool: &crate::db::Pool) -> anyhow::Result<usize> {
    let cutoff = chrono::Utc::now()
        - chrono::Duration::from_std(STALLED_AFTER).unwrap_or(chrono::Duration::minutes(5));
    let stale =
        // cross-tenant: finds stalled steps across every workspace; each is settled pinned to its own workspace below.
        crate::sync::session::background_run(pool, "scheduler:helpdesk_import_settle_scan", |conn| {
            repo::stale_helpdesk_jobs_everywhere(conn, cutoff)
        })
        .map_err(|e| anyhow::anyhow!("scan stalled helpdesk imports: {e}"))?;
    let mut settled = 0;
    for (workspace_id, id) in stale {
        match crate::sync::session::run_in_workspace(
            pool,
            "scheduler:helpdesk_import_settle",
            workspace_id,
            |conn| settle(conn, id),
        ) {
            Ok(()) => settled += 1,
            Err(e) => {
                tracing::warn!(id = %id, error = %e, "couldn't put back a stalled helpdesk import")
            }
        }
    }
    Ok(settled)
}

/// Why a step can't start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotStarted {
    /// The job is in this status, not one the step starts from.
    Status(String),
    /// This other helpdesk import in the workspace has a step running.
    Busy(Uuid),
}

impl NotStarted {
    pub fn message(&self, from: &[&str]) -> String {
        match self {
            NotStarted::Status(s) => format!(
                "The import is {s}; this step needs it to be {}.",
                from.join(" or ")
            ),
            NotStarted::Busy(other) => format!(
                "Another helpdesk import in this workspace ({other}) is running a step. Wait for it to finish, or cancel it."
            ),
        }
    }
}

/// The helpdesk import in `workspace_id`, other than `except`, whose step is
/// running, once any stalled step there has been put back. In the caller's
/// transaction, under the workspace's step lock: putting back locks several
/// job rows, which happens only under that lock (see [`begin_step`]).
pub fn running_in(
    conn: &mut DbConnection,
    workspace_id: i32,
    except: Uuid,
) -> diesel::QueryResult<Option<Uuid>> {
    repo::lock_helpdesk_steps(conn, workspace_id)?;
    settle_stale_in(conn, workspace_id)?;
    repo::running_helpdesk_job(conn, workspace_id, except)
}

/// Start a step: move job `id` from one of `from` to `to` with a new step
/// id, unless another helpdesk import in its workspace has a step running
/// (a stalled one is put back first). The one way a helpdesk step starts,
/// so a workspace runs one at a time and a removal never runs beside an
/// import of the same tickets. In the caller's transaction; the returned
/// job carries the step's id.
///
/// Locks in one order: the workspace's step lock, then job rows (the
/// stalled ones it puts back, by id, then this one). Everything else that
/// locks a job row without the step lock locks that row alone, so nothing
/// waits on this while holding a row it wants.
pub fn begin_step(
    conn: &mut DbConnection,
    id: Uuid,
    from: &[&str],
    to: &str,
    also: ImportJobUpdate,
) -> diesel::QueryResult<Result<ImportJob, NotStarted>> {
    let workspace_id = repo::get(conn, id)?.workspace_id;
    repo::lock_helpdesk_steps(conn, workspace_id)?;
    if let Some(other) = running_in(conn, workspace_id, id)? {
        return Ok(Err(NotStarted::Busy(other)));
    }
    let job = repo::get_for_update(conn, id)?;
    if stalled(&job, chrono::Utc::now()) {
        settle(conn, id)?;
    }
    let job = repo::get(conn, id)?;
    if !from.contains(&job.status.as_str()) {
        return Ok(Err(NotStarted::Status(job.status)));
    }
    let job = repo::update(
        conn,
        id,
        ImportJobUpdate {
            status: Some(to.to_string()),
            error_message: Some(None),
            step_id: Some(Some(Uuid::now_v7())),
            ..also
        },
    )?;
    Ok(Ok(job))
}

/// Finish step `step_id` of job `id`, in the caller's transaction: under
/// the job's row lock, and only while the job still names the step, `leave`
/// runs (what the step leaves beside the job: its report or samples, its
/// unpacked copy discarded) and `update` is recorded with the step id
/// cleared. A step a cancel, a stall recovery or a later step has overtaken
/// leaves nothing, so it can neither remove a later step's copy nor
/// overwrite its files; a later step can't start until this one's files
/// are down. Whether the step was still the job's.
pub fn finish_step(
    conn: &mut DbConnection,
    id: Uuid,
    step_id: Uuid,
    update: ImportJobUpdate,
    leave: impl FnOnce(),
) -> diesel::QueryResult<bool> {
    let job = repo::get_for_update(conn, id)?;
    if job.step_id != Some(step_id) {
        return Ok(false);
    }
    leave();
    let finished = repo::update_if_step(
        conn,
        id,
        step_id,
        ImportJobUpdate {
            step_id: Some(None),
            ..update
        },
    )?;
    Ok(finished.is_some())
}

/// Cancel job `id`'s running step, in the caller's transaction: the job
/// moves on as a stopped step leaves it and its step id is cleared, so the
/// step's next beat cancels it on whichever instance runs it. The cancelled
/// step's id, for [`cancel_running`], or `None` when no step was running.
pub fn cancel(conn: &mut DbConnection, id: Uuid) -> diesel::QueryResult<Option<(ImportJob, Uuid)>> {
    let job = repo::get_for_update(conn, id)?;
    if !repo::HELPDESK_RUNNING.contains(&job.status.as_str()) {
        return Ok(None);
    }
    let step = job.step_id.unwrap_or_else(Uuid::nil);
    let job = repo::update(conn, id, stopped(&job, CANCELLED))?;
    Ok(Some((job, step)))
}

static RUNNING_STEPS: Lazy<Mutex<HashMap<Uuid, CancellationToken>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

/// Cancel step `step_id` at once if this instance runs it.
pub fn cancel_running(step_id: Uuid) {
    if let Ok(steps) = RUNNING_STEPS.lock() {
        if let Some(token) = steps.get(&step_id) {
            token.cancel();
        }
    }
}

/// A running step: its token, registered by step id for
/// [`cancel_running`], and its beat, which marks the job alive while the
/// job still names this step and cancels the token once it doesn't. Ends
/// with the step.
pub struct StepBeat {
    step_id: Uuid,
    token: CancellationToken,
    task: tokio::task::JoinHandle<()>,
}

impl StepBeat {
    pub fn start(tc: crate::extractors::TenantConn, job_id: Uuid, step_id: Uuid) -> Self {
        Self::every(tc, job_id, step_id, BEAT)
    }

    pub fn every(
        tc: crate::extractors::TenantConn,
        job_id: Uuid,
        step_id: Uuid,
        every: Duration,
    ) -> Self {
        let token = CancellationToken::new();
        if let Ok(mut steps) = RUNNING_STEPS.lock() {
            steps.insert(step_id, token.clone());
        }
        let beat_token = token.clone();
        let task = tokio::spawn(async move {
            let mut ticker = tokio::time::interval(every);
            ticker.tick().await;
            loop {
                tokio::select! {
                    _ = ticker.tick() => {}
                    _ = beat_token.cancelled() => break,
                }
                let mut tc = tc.clone();
                let beat = tokio::task::spawn_blocking(move || {
                    tc.run(|conn| repo::heartbeat_step(conn, job_id, step_id))
                })
                .await;
                if let Ok(Ok(0)) = beat {
                    beat_token.cancel();
                    break;
                }
            }
        });
        Self {
            step_id,
            token,
            task,
        }
    }

    pub fn token(&self) -> CancellationToken {
        self.token.clone()
    }
}

impl Drop for StepBeat {
    fn drop(&mut self) {
        self.task.abort();
        if let Ok(mut steps) = RUNNING_STEPS.lock() {
            steps.remove(&self.step_id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn mapping_choices_read_as_the_wizard_sends_them() {
        let m: MappingChoices = serde_json::from_value(serde_json::json!({
            "numbers": "after",
            "states": { "open": 4, "on_hold": 5 },
            "types": { "incident": null, "question": 9 },
        }))
        .expect("mapping");
        let o = WizardOptions::default().with_mapping(m);
        assert_eq!(o.numbers, Numbers::After);
        assert_eq!(o.mapping.states.get(&bundle::StatusKind::Open), Some(&4));
        assert_eq!(o.mapping.types.get("incident"), Some(&None));
        assert_eq!(o.mapping.types.get("question"), Some(&Some(9)));
        assert!(
            serde_json::from_value::<MappingChoices>(serde_json::json!({ "nope": 1 })).is_err()
        );
    }

    #[test]
    fn choices_reject_unknown_fields_and_normalise_addresses() {
        assert!(serde_json::from_value::<PeopleChoices>(serde_json::json!({"nope": 1})).is_err());
        let o = WizardOptions::default().with_people(PeopleChoices {
            agent_map: [(
                " Ann@Old.example ".to_string(),
                "ANN@new.example".to_string(),
            )]
            .into_iter()
            .collect(),
            create_agents: true,
            allow_missing_people: false,
        });
        assert_eq!(
            o.agent_map.get("ann@old.example").map(String::as_str),
            Some("ann@new.example")
        );
        assert!(o.invalid(true).is_some(), "no new staff on hosted");
        assert!(o.invalid(false).is_none());
    }

    fn zip_of(entries: &[(&str, &[u8])]) -> std::fs::File {
        let file = tempfile::tempfile().expect("temp");
        let mut zip = zip::ZipWriter::new(file);
        for (name, bytes) in entries {
            zip.start_file(*name, zip::write::SimpleFileOptions::default())
                .expect("entry");
            zip.write_all(bytes).expect("write");
        }
        let mut file = zip.finish().expect("finish");
        use std::io::Seek;
        file.rewind().expect("rewind");
        file
    }

    #[test]
    fn a_zipped_bundle_directory_unpacks_and_strays_stay_out() {
        let dir = tempfile::tempdir().expect("dir");
        let into = Bundle::create(dir.path().join("b")).expect("bundle");
        let file = zip_of(&[
            ("export/manifest.json", b"{}"),
            ("export/tickets.jsonl", b"{}\n"),
            ("export/people.jsonl", b""),
            ("export/files/att_1", b"bytes"),
            ("export/files/nested/deep", b"no"),
            ("export/notes.txt", b"no"),
            ("elsewhere/tickets.jsonl", b"no"),
        ]);
        unpack(
            file,
            &into,
            &limits::archive_options(1 << 20),
            &CancellationToken::new(),
        )
        .expect("unpack");
        let root = into.root();
        assert_eq!(std::fs::read(root.join("manifest.json")).unwrap(), b"{}");
        assert_eq!(std::fs::read(root.join("tickets.jsonl")).unwrap(), b"{}\n");
        assert_eq!(std::fs::read(root.join("files/att_1")).unwrap(), b"bytes");
        assert!(!root.join("notes.txt").exists());
        assert!(!root.join("files/nested").exists());
        assert!(!root.join("notes.txt").exists());
    }

    #[test]
    fn a_zip_with_a_path_out_of_it_is_refused_whole() {
        let dir = tempfile::tempdir().expect("dir");
        let into = Bundle::create(dir.path().join("b")).expect("bundle");
        let file = zip_of(&[("manifest.json", b"{}"), ("files/../../escape", b"no")]);
        assert!(unpack(
            file,
            &into,
            &limits::archive_options(1 << 20),
            &CancellationToken::new()
        )
        .is_err());
        assert!(!dir.path().join("escape").exists());
        assert!(
            !into.root().join("manifest.json").exists(),
            "nothing copied"
        );
    }

    #[test]
    fn a_zip_without_a_manifest_is_no_bundle() {
        let dir = tempfile::tempdir().expect("dir");
        let into = Bundle::create(dir.path().join("b")).expect("bundle");
        let refused = unpack(
            zip_of(&[("tickets.jsonl", b"")]),
            &into,
            &limits::archive_options(1 << 20),
            &CancellationToken::new(),
        )
        .unwrap_err();
        assert_eq!(refused.code, "helpdesk_bundle_no_manifest");
    }

    #[test]
    fn a_cancelled_unpack_stops_before_copying() {
        let dir = tempfile::tempdir().expect("dir");
        let into = Bundle::create(dir.path().join("b")).expect("bundle");
        let token = CancellationToken::new();
        token.cancel();
        let refused = unpack(
            zip_of(&[("manifest.json", b"{}")]),
            &into,
            &limits::archive_options(1 << 20),
            &token,
        )
        .unwrap_err();
        assert_eq!(refused.code, "helpdesk_import_cancelled");
        assert!(!into.root().join("manifest.json").exists());
    }
}
