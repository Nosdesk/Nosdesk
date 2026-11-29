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
//!   died. It touches only names it writes, so the root may be a directory
//!   shared with other files.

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
    // The root may be a directory shared with other files: created when
    // missing, never changed. What is ours under it is owner-only.
    let parent = root().join(workspace_id.to_string());
    std::fs::create_dir_all(root())?;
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
    if let Ok(entries) = std::fs::read_dir(&parent) {
        for entry in entries.flatten() {
            if ours(&entry.file_name().to_string_lossy()) == Some((job_id, true)) {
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

/// What a name in a workspace's directory is, if it is one of ours: a
/// copy (`<job>`) or a partial copy (`<job>.<32 hex>.partial`).
fn ours(name: &str) -> Option<(Uuid, bool)> {
    if let Ok(id) = Uuid::parse_str(name) {
        return (name == id.to_string()).then_some((id, false));
    }
    let rest = name.strip_suffix(".partial")?;
    let (id, tag) = rest.split_once('.')?;
    let id = Uuid::parse_str(id).ok().filter(|u| id == u.to_string())?;
    (tag.len() == 32 && tag.bytes().all(|b| b.is_ascii_hexdigit())).then_some((id, true))
}

/// Every copy under `root`. Only names this module writes count:
/// `<root>/<workspace id>/<job>` and its partial form. Anything else there,
/// in a directory shared with other files, is never touched.
pub fn list(root: &Path) -> Vec<Found> {
    let mut found = Vec::new();
    let Ok(workspaces) = std::fs::read_dir(root) else {
        return found;
    };
    let now = SystemTime::now();
    for ws in workspaces.flatten() {
        let name = ws.file_name().to_string_lossy().into_owned();
        let Some(workspace_id) = name
            .parse::<i32>()
            .ok()
            .filter(|n| *n > 0 && n.to_string() == name)
        else {
            continue;
        };
        if !ws.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(ws.path()) else {
            continue;
        };
        for entry in entries.flatten() {
            let Some((job_id, partial)) = ours(&entry.file_name().to_string_lossy()) else {
                continue;
            };
            if !entry.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            let age = entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|m| now.duration_since(m).ok())
                .unwrap_or_default();
            found.push(Found {
                workspace_id,
                job_id,
                partial,
                path: entry.path(),
                age,
            });
        }
    }
    found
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

/// Delete every copy under `root` [`keeps`] doesn't keep. Returns how many
/// went.
pub fn sweep_in(pool: &Pool, root: &Path) -> anyhow::Result<usize> {
    let found = list(root);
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

    #[test]
    fn only_names_this_module_writes_are_its_own() {
        let id = Uuid::now_v7();
        assert_eq!(ours(&id.to_string()), Some((id, false)));
        let partial = format!("{id}.{}.partial", Uuid::now_v7().simple());
        assert_eq!(ours(&partial), Some((id, true)));
        for not_ours in [
            "notes.txt".to_string(),
            format!("{id}.partial"),
            format!("{id}.xyz.partial"),
            id.to_string().to_uppercase(),
            format!("{id}.backup"),
        ] {
            assert_eq!(ours(&not_ours), None, "{not_ours}");
        }
    }
}
