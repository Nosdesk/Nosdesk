//! The helpdesk import as a job an admin steps through (the wizard), on one
//! `import_jobs` row of type `helpdesk` from upload to Done:
//!
//! 1. Upload streams the file to `imports/{job}/upload.zip` under the
//!    deployment's cap ([`upload_cap`]) and starts the survey: the bundle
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
//! The bundle is a directory on the server's disk ([`work_dir`]), rebuilt
//! from the stored upload whenever a step finds it missing
//! ([`materialize`]), so any instance can run any step. A background step
//! silent for [`STALLED_AFTER`] died with its process and is put back
//! ([`settle`]).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::bundle::{self, Bundle};
use super::loader::{self, LoadOptions, Mapping, NumberPolicy};
use crate::db::DbConnection;
use crate::models::{ImportJob, ImportJobUpdate};
use crate::repository::imports as repo;
use crate::services::imports::refusal::Refused;
use crate::services::upload_intake::spool;
use crate::services::uploaded_archive::{ArchiveLimits, ArchiveOptions, SafeArchive};
use crate::utils::storage::Storage;

pub const JOB_TYPE: &str = loader::JOB_TYPE;

/// Largest upload, in bytes. `0` or `unlimited` lifts the cap. Unset, a
/// hosted deployment takes [`HOSTED_UPLOAD_CAP`] and a self-hosted one has
/// none.
pub const MAX_UPLOAD_ENV: &str = "HELPDESK_IMPORT_MAX_UPLOAD_BYTES";

/// Where bundles are unpacked; the system temp directory otherwise.
pub const WORK_DIR_ENV: &str = "HELPDESK_IMPORT_WORK_DIR";

/// The hosted cap: room for a small team's helpdesk with its files. Larger
/// moves are support-run.
pub const HOSTED_UPLOAD_CAP: u64 = 2 * 1024 * 1024 * 1024;

/// Tickets the check renders for Review.
pub const SAMPLE_TICKETS: usize = 5;

/// A background step silent this long died with its process.
pub const STALLED_AFTER: Duration = Duration::from_secs(5 * 60);

/// The cap for a deployment, from [`MAX_UPLOAD_ENV`]'s value.
pub fn upload_cap(hosted: bool, raw: Option<&str>) -> Option<u64> {
    let default = hosted.then_some(HOSTED_UPLOAD_CAP);
    match raw.map(str::trim).filter(|s| !s.is_empty()) {
        Some(v) if v == "0" || v.eq_ignore_ascii_case("unlimited") => None,
        Some(v) => v.parse().ok().or(default),
        None => default,
    }
}

/// The cap this process runs with.
pub fn configured_upload_cap() -> Option<u64> {
    upload_cap(
        crate::middleware::workspace_context::is_hosted(),
        std::env::var(MAX_UPLOAD_ENV).ok().as_deref(),
    )
}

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

    /// The loader's options for a run of `job_id` by `actor`.
    pub fn load_options(&self, job_id: Uuid, workspace_id: i32, actor: Uuid) -> LoadOptions {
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
            cancel: tokio_util::sync::CancellationToken::new(),
            adopt_job: true,
            mapping: self.mapping.clone(),
        }
    }
}

/// Where job `job_id`'s bundle is unpacked.
pub fn work_dir(workspace_id: i32, job_id: Uuid) -> PathBuf {
    let base = std::env::var_os(WORK_DIR_ENV)
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("nosdesk-helpdesk-import"));
    base.join(workspace_id.to_string()).join(job_id.to_string())
}

/// Delete the job's unpacked bundle. It is a copy of a customer's
/// helpdesk; the stored upload rebuilds it if a later step needs it.
pub fn discard_work_dir(workspace_id: i32, job_id: Uuid) {
    let dir = work_dir(workspace_id, job_id);
    if let Err(e) = std::fs::remove_dir_all(&dir) {
        if e.kind() != std::io::ErrorKind::NotFound {
            tracing::warn!(dir = %dir.display(), error = %e, "couldn't delete a helpdesk bundle");
        }
    }
}

fn unreadable(e: impl std::fmt::Display) -> Refused {
    Refused::new(
        "helpdesk_bundle_unreadable",
        format!("The file can't be read as a helpdesk export: {e}"),
    )
}

/// The job's bundle, ready to plan or load: the unpacked copy, or a new one
/// built from the stored upload. Built beside its final place and moved in
/// whole, so a bundle that is there is complete.
pub async fn materialize(
    storage: Arc<dyn Storage>,
    workspace_id: i32,
    job_id: Uuid,
    source: &JobSource,
) -> Result<Bundle, Refused> {
    let dir = work_dir(workspace_id, job_id);
    if dir.join(bundle::MANIFEST).is_file() {
        let found = Bundle::open(&dir);
        if found.read_manifest().is_ok() {
            return Ok(found);
        }
    }
    let parent = dir.parent().map(Path::to_path_buf).unwrap_or_default();
    std::fs::create_dir_all(&parent).map_err(unreadable)?;
    let partial = parent.join(format!("{job_id}.{}.partial", Uuid::now_v7().simple()));
    let built = Bundle::create(&partial).map_err(unreadable)?;
    let result = fill(storage, job_id, source, &built).await;
    if let Err(e) = result {
        let _ = std::fs::remove_dir_all(&partial);
        return Err(e);
    }
    if let Err(e) = built.read_manifest() {
        let _ = std::fs::remove_dir_all(&partial);
        return Err(unreadable(e));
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
    Ok(Bundle::open(&dir))
}

async fn fill(
    storage: Arc<dyn Storage>,
    job_id: Uuid,
    source: &JobSource,
    into: &Bundle,
) -> Result<(), Refused> {
    let upload = spool::fetch(storage.as_ref(), &upload_key(job_id), None)
        .await
        .map_err(|e| Refused::new("helpdesk_upload_missing", format!("{e:?}")))?;
    match source.input {
        Input::Bundle => {
            let file = upload.open().map_err(unreadable)?;
            let root = into.clone();
            let cap = configured_upload_cap();
            tokio::task::spawn_blocking(move || unpack(file, &root, cap))
                .await
                .map_err(unreadable)?
        }
        Input::Zendesk => {
            use super::zendesk::{self, ZendeskSource};
            let subdomain = source.subdomain.as_deref().unwrap_or_default();
            let zd = ZendeskSource::for_export(subdomain)
                .map_err(|e| Refused::new("helpdesk_zendesk_subdomain", e.to_string()))?
                .without_api_fill();
            zendesk::read_export(
                &zd,
                &[upload.path().to_path_buf()],
                into,
                &|_: &super::source::FetchProgress| {},
                tokio_util::sync::CancellationToken::new(),
            )
            .await
            .map(|_| ())
            .map_err(unreadable)
        }
    }
}

/// The names a bundle zip holds, beside `files/`.
const BUNDLE_FILES: [&str; 4] = [
    bundle::MANIFEST,
    bundle::PEOPLE,
    bundle::ORGANIZATIONS,
    bundle::TICKETS,
];

fn archive_limits(cap: Option<u64>) -> ArchiveLimits {
    // Uncompressed: JSON lines deflate well, so allow far more than the
    // upload, and let the per-entry ratio stop a bomb.
    let total = cap.map_or(u64::MAX, |c| c.saturating_mul(20));
    ArchiveLimits {
        max_entries: 2_000_000,
        max_entry_bytes: total,
        max_total_bytes: total,
        max_ratio: 200,
        ratio_floor_bytes: 1024 * 1024,
        max_depth: 8,
        max_segment_bytes: 255,
    }
}

/// Whether `name` is an attachment file name a bundle writes
/// (`bundle::Bundle::file_path`): letters, digits, `-` and `_`.
fn is_file_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Copy a bundle zip's files into `into`. The zip may hold the bundle at
/// its top or inside one folder (a zipped directory). Anything else in it
/// is left out. Every file is created new: nothing in the zip can replace
/// or point at another.
pub fn unpack(file: std::fs::File, into: &Bundle, cap: Option<u64>) -> Result<(), Refused> {
    let mut archive = SafeArchive::open(file, &ArchiveOptions::single(archive_limits(cap)))?;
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
        let mut out = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&target)
            .map_err(unreadable)?;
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
        && matches!(job.status.as_str(), "checking" | "committing")
        && now - job.updated_at
            > chrono::Duration::from_std(STALLED_AFTER).unwrap_or(chrono::Duration::minutes(5))
}

/// What a stalled survey or check leaves.
pub const CHECK_STOPPED: &str = "The check stopped before it finished. Check again.";

/// What a stalled run leaves. Nothing it wrote is lost or written twice:
/// the id map carries on from where it stopped.
pub const RUN_STOPPED: &str =
    "The import stopped before it finished. Run it again to carry on from where it stopped.";

/// Put a stalled job back, under its row lock, in the caller's transaction.
pub fn settle(conn: &mut DbConnection, id: Uuid) -> diesel::QueryResult<()> {
    let job = repo::get_for_update(conn, id)?;
    if !stalled(&job, chrono::Utc::now()) {
        return Ok(());
    }
    let surveyed = JobSource::of(&job).is_some_and(|s| s.survey.is_some());
    let (status, message) = match job.status.as_str() {
        "checking" if surveyed => ("parsed", CHECK_STOPPED),
        "checking" => ("failed", CHECK_STOPPED),
        _ => ("failed", RUN_STOPPED),
    };
    repo::update(
        conn,
        id,
        ImportJobUpdate {
            status: Some(status.to_string()),
            error_message: Some(Some(message.to_string())),
            ..Default::default()
        },
    )?;
    tracing::warn!(id = %id, status, "stalled helpdesk import put back");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn hosted_has_a_cap_self_hosted_none_and_the_setting_wins() {
        assert_eq!(upload_cap(true, None), Some(HOSTED_UPLOAD_CAP));
        assert_eq!(upload_cap(false, None), None);
        assert_eq!(upload_cap(true, Some("1048576")), Some(1_048_576));
        assert_eq!(upload_cap(false, Some("5000")), Some(5000));
        assert_eq!(upload_cap(true, Some("0")), None);
        assert_eq!(upload_cap(true, Some("Unlimited")), None);
        assert_eq!(upload_cap(true, Some("lots")), Some(HOSTED_UPLOAD_CAP));
        assert_eq!(upload_cap(false, Some(" ")), None);
    }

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
        unpack(file, &into, Some(1 << 20)).expect("unpack");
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
        assert!(unpack(file, &into, None).is_err());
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
        let refused = unpack(zip_of(&[("tickets.jsonl", b"")]), &into, None).unwrap_err();
        assert_eq!(refused.code, "helpdesk_bundle_no_manifest");
    }
}
