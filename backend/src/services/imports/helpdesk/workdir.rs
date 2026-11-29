//! The unpacked copy of a helpdesk import: one owner for where it lives, who
//! may read it, and when it goes.
//!
//! A job's bundle is unpacked to `<root>/<workspace>/<job>` (directories
//! 0700, files 0600), built beside its place as `<job>.<n>.partial` and
//! moved in whole. It is a copy of a customer's helpdesk, so it lives only
//! while a step needs it:
//!
//! - the job's own steps discard it when they end the job (a run that
//!   finished or failed, a check or survey that failed, a delete, a
//!   cancel), and the stored upload rebuilds it if a later step needs it;
//! - [`sweep`], at startup and hourly, deletes every copy whose job is gone
//!   (deleted, discarded, pruned, its workspace purged) or ended, or has sat
//!   idle past [`IDLE_TTL`], and every partial copy left by a step that
//!   died.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use uuid::Uuid;

use crate::db::Pool;

/// Where bundles are unpacked; the system temp directory otherwise.
pub const WORK_DIR_ENV: &str = "HELPDESK_IMPORT_WORK_DIR";

/// A copy whose job is waiting on the admin (surveyed, checked, or failed
/// and resumable) is kept this long after the job last moved.
pub const IDLE_TTL: Duration = Duration::from_secs(24 * 60 * 60);

/// A partial copy older than this belongs to a step that died.
pub const PARTIAL_TTL: Duration = Duration::from_secs(6 * 60 * 60);

/// The statuses of a job whose step is running: its copy is in use.
const RUNNING: [&str; 3] = ["checking", "committing", "removing"];

/// The statuses of a job waiting on the admin: its copy saves a rebuild.
const WAITING: [&str; 3] = ["parsed", "dry_run_done", "failed"];

pub fn root() -> PathBuf {
    std::env::var_os(WORK_DIR_ENV)
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("nosdesk-helpdesk-import"))
}

/// Where job `job_id`'s bundle is unpacked.
pub fn dir(workspace_id: i32, job_id: Uuid) -> PathBuf {
    root()
        .join(workspace_id.to_string())
        .join(job_id.to_string())
}

/// The directory that holds a workspace's copies, created owner-only.
pub fn workspace_dir(workspace_id: i32) -> std::io::Result<PathBuf> {
    let parent = root().join(workspace_id.to_string());
    super::bundle::private_dir(&root())?;
    super::bundle::private_dir(&parent)?;
    Ok(parent)
}

/// A new partial copy's place for job `job_id`.
pub fn partial(workspace_id: i32, job_id: Uuid) -> std::io::Result<PathBuf> {
    Ok(workspace_dir(workspace_id)?.join(format!("{job_id}.{}.partial", Uuid::now_v7().simple())))
}

/// Make every file under `dir` owner-only (0600, directories 0700), whatever
/// wrote it.
pub fn secure(dir: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let meta = std::fs::symlink_metadata(dir)?;
        if meta.is_dir() {
            std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
            for entry in std::fs::read_dir(dir)? {
                secure(&entry?.path())?;
            }
        } else if meta.is_file() {
            std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o600))?;
        }
    }
    #[cfg(not(unix))]
    let _ = dir;
    Ok(())
}

fn remove(path: &Path) {
    let result = if path.is_dir() {
        std::fs::remove_dir_all(path)
    } else {
        std::fs::remove_file(path)
    };
    if let Err(e) = result {
        if e.kind() != std::io::ErrorKind::NotFound {
            tracing::warn!(error = %e, "couldn't delete a helpdesk import copy");
        }
    }
}

/// Delete job `job_id`'s copy and any partial one.
pub fn discard(workspace_id: i32, job_id: Uuid) {
    remove(&dir(workspace_id, job_id));
    let parent = root().join(workspace_id.to_string());
    let prefix = format!("{job_id}.");
    if let Ok(entries) = std::fs::read_dir(&parent) {
        for entry in entries.flatten() {
            if entry.file_name().to_string_lossy().starts_with(&prefix) {
                remove(&entry.path());
            }
        }
    }
}

/// One copy on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub workspace_id: i32,
    pub job_id: Uuid,
    pub partial: bool,
    pub path: PathBuf,
    pub age: Duration,
}

/// Every copy under `root`, and anything else there that isn't one.
pub fn list(root: &Path) -> (Vec<Found>, Vec<PathBuf>) {
    let mut found = Vec::new();
    let mut strays = Vec::new();
    let Ok(workspaces) = std::fs::read_dir(root) else {
        return (found, strays);
    };
    let now = SystemTime::now();
    for ws in workspaces.flatten() {
        let Some(workspace_id) = ws.file_name().to_str().and_then(|n| n.parse::<i32>().ok()) else {
            strays.push(ws.path());
            continue;
        };
        let Ok(entries) = std::fs::read_dir(ws.path()) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let partial = name.ends_with(".partial");
            let id = name.split('.').next().and_then(|i| Uuid::parse_str(i).ok());
            let age = entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|m| now.duration_since(m).ok())
                .unwrap_or_default();
            match id {
                Some(job_id) => found.push(Found {
                    workspace_id,
                    job_id,
                    partial,
                    path: entry.path(),
                    age,
                }),
                None => strays.push(entry.path()),
            }
        }
    }
    (found, strays)
}

/// Whether a copy of a job in `status`, last moved `idle` ago, is kept.
/// `None` is a job that no longer exists.
pub fn keeps(found: &Found, status: Option<&str>, idle: Duration) -> bool {
    match status {
        None => false,
        Some(s) if RUNNING.contains(&s) => !found.partial || found.age < PARTIAL_TTL,
        Some(s) if WAITING.contains(&s) => !found.partial && idle < IDLE_TTL,
        Some(_) => false,
    }
}

/// [`sweep_in`] the configured root.
pub fn sweep(pool: &Pool) -> anyhow::Result<usize> {
    sweep_in(pool, &root())
}

/// Delete every copy under `root` [`keeps`] doesn't keep, and anything there
/// that isn't a copy. Returns how many went.
pub fn sweep_in(pool: &Pool, root: &Path) -> anyhow::Result<usize> {
    let (found, strays) = list(root);
    let ids: Vec<Uuid> = found.iter().map(|f| f.job_id).collect();
    let states = if ids.is_empty() {
        Default::default()
    } else {
        // cross-tenant: the copies on disk belong to any workspace; only their jobs' status is read.
        crate::sync::session::background_run(pool, "scheduler:helpdesk_import_sweep", |conn| {
            crate::repository::imports::job_states(conn, &ids)
        })
        .map_err(|e| anyhow::anyhow!("read helpdesk import jobs: {e}"))?
    };
    let now = chrono::Utc::now();
    let mut removed = 0;
    for f in &found {
        let state = states.get(&f.job_id);
        let idle = state
            .and_then(|(_, at)| (now - *at).to_std().ok())
            .unwrap_or_default();
        if !keeps(f, state.map(|(s, _)| s.as_str()), idle) {
            remove(&f.path);
            removed += 1;
        }
    }
    for s in &strays {
        remove(s);
        removed += 1;
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(partial: bool, age: Duration) -> Found {
        Found {
            workspace_id: 1,
            job_id: Uuid::now_v7(),
            partial,
            path: PathBuf::new(),
            age,
        }
    }

    #[test]
    fn a_copy_lives_only_while_its_job_needs_it() {
        let fresh = found(false, Duration::ZERO);
        let hour = Duration::from_secs(3600);
        for running in RUNNING {
            assert!(keeps(&fresh, Some(running), IDLE_TTL * 3), "{running}");
        }
        for waiting in WAITING {
            assert!(keeps(&fresh, Some(waiting), hour), "{waiting}");
            assert!(
                !keeps(&fresh, Some(waiting), IDLE_TTL),
                "{waiting} idle too long"
            );
        }
        for ended in ["done", "removing_done", "anything"] {
            assert!(!keeps(&fresh, Some(ended), Duration::ZERO), "{ended}");
        }
        assert!(!keeps(&fresh, None, Duration::ZERO), "job gone");

        let partial = found(true, hour);
        assert!(
            keeps(&partial, Some("checking"), Duration::ZERO),
            "being built"
        );
        assert!(!keeps(
            &found(true, PARTIAL_TTL),
            Some("checking"),
            Duration::ZERO
        ));
        assert!(
            !keeps(&partial, Some("parsed"), Duration::ZERO),
            "nobody builds it"
        );
    }
}
