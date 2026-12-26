//! How much disk and memory a helpdesk import may use: the one place every
//! bound on an upload, an unpacked bundle, an export read, the files a run
//! downloads, the tickets and people a step holds and the steps a process
//! runs at once comes from. Nothing here is unlimited, self-hosted
//! included; an operator raises a bound by setting it.

use std::path::Path;

use crate::services::imports::refusal::Refused;
use crate::services::uploaded_archive::{ArchiveLimits, ArchiveOptions};

const GIB: u64 = 1024 * 1024 * 1024;

/// Largest upload, in bytes. Unset, [`HOSTED_UPLOAD_CAP`] on hosted and
/// [`SELF_HOSTED_UPLOAD_CAP`] self-hosted.
pub const MAX_UPLOAD_ENV: &str = "HELPDESK_IMPORT_MAX_UPLOAD_BYTES";

/// The hosted cap: room for a small team's helpdesk with its files. Larger
/// moves are support-run.
pub const HOSTED_UPLOAD_CAP: u64 = 2 * GIB;

/// The self-hosted default: high, since the operator owns the disk, but a
/// bound all the same.
pub const SELF_HOSTED_UPLOAD_CAP: u64 = 20 * GIB;

/// An upload unpacks to at most this many times its cap, and the files a run
/// downloads come to at most as much again.
pub const UNPACK_FACTOR: u64 = 4;

/// Files in one bundle or export.
pub const MAX_ENTRIES: usize = 200_000;

/// Uncompressed to compressed size, per entry: JSON lines deflate well, a
/// bomb far better.
pub const MAX_RATIO: u64 = 100;

/// Disk left free beside what an unpack needs.
pub const DISK_HEADROOM: u64 = GIB;

/// The cap for a deployment, from [`MAX_UPLOAD_ENV`]'s value. Only a size
/// changes it.
pub fn upload_cap(hosted: bool, raw: Option<&str>) -> u64 {
    let default = if hosted {
        HOSTED_UPLOAD_CAP
    } else {
        SELF_HOSTED_UPLOAD_CAP
    };
    raw.map(str::trim)
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|n| *n > 0)
        .unwrap_or(default)
}

/// The cap this process runs with: the operator's ([`set_overrides`]),
/// else the setting's.
pub fn configured_upload_cap() -> u64 {
    if let Some(cap) = overrides().upload_cap {
        return cap;
    }
    upload_cap(
        crate::middleware::workspace_context::is_hosted(),
        std::env::var(MAX_UPLOAD_ENV).ok().as_deref(),
    )
}

/// People (and organisations) one import may hold in memory. Unset,
/// [`DEFAULT_MAX_PEOPLE`].
pub const MAX_PEOPLE_ENV: &str = "HELPDESK_IMPORT_MAX_PEOPLE";

/// Room for a large school district's people with plenty to spare.
pub const DEFAULT_MAX_PEOPLE: u64 = 250_000;

/// What one person may take in memory on average, for the bytes bound that
/// goes with the count: a highly compressed export of a few huge records is
/// as bad as one of millions of small ones.
pub const BYTES_PER_PERSON: u64 = 4 * 1024;

/// The longest record a source export may hold, by default.
pub const DEFAULT_MAX_RECORD_BYTES: u64 = 16 * 1024 * 1024;

/// Tickets one import may hold in memory (each one's id, while a step reads
/// them). Unset, [`HOSTED_MAX_TICKETS`] on hosted and
/// [`SELF_HOSTED_MAX_TICKETS`] self-hosted.
pub const MAX_TICKETS_ENV: &str = "HELPDESK_IMPORT_MAX_TICKETS";

/// The hosted bound: a small team's helpdesk many times over. Larger moves
/// are support-run.
pub const HOSTED_MAX_TICKETS: u64 = 250_000;

/// The self-hosted default: high, since the operator owns the memory, but a
/// bound all the same.
pub const SELF_HOSTED_MAX_TICKETS: u64 = 2_000_000;

/// The longest source id a ticket or person may have, in bytes: an id is
/// held once per ticket or person, so its length is bounded with their
/// number.
pub const MAX_SOURCE_ID_BYTES: usize = 255;

/// What an operator raises for one CLI run (`nosdesk-cli import helpdesk`):
/// the process's own bounds, set once at its start.
#[derive(Debug, Clone, Copy, Default)]
pub struct Overrides {
    pub upload_cap: Option<u64>,
    pub max_people: Option<u64>,
    pub max_tickets: Option<u64>,
    pub max_record_bytes: Option<u64>,
}

static OVERRIDES: std::sync::OnceLock<Overrides> = std::sync::OnceLock::new();

/// Raise this process's bounds. Only the operator CLI calls it.
pub fn set_overrides(o: Overrides) {
    let _ = OVERRIDES.set(o);
}

fn overrides() -> Overrides {
    OVERRIDES.get().copied().unwrap_or_default()
}

/// People one import may hold.
pub fn max_people() -> u64 {
    overrides()
        .max_people
        .or_else(|| {
            std::env::var(MAX_PEOPLE_ENV)
                .ok()
                .and_then(|v| v.trim().parse().ok())
                .filter(|n| *n > 0)
        })
        .unwrap_or(DEFAULT_MAX_PEOPLE)
}

/// Tickets one import may hold, for a deployment, from
/// [`MAX_TICKETS_ENV`]'s value. Only a count changes it.
pub fn tickets_bound(hosted: bool, raw: Option<&str>) -> u64 {
    let default = if hosted {
        HOSTED_MAX_TICKETS
    } else {
        SELF_HOSTED_MAX_TICKETS
    };
    raw.map(str::trim)
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|n| *n > 0)
        .unwrap_or(default)
}

/// Tickets one import may hold in this process.
pub fn max_tickets() -> u64 {
    overrides().max_tickets.unwrap_or_else(|| {
        tickets_bound(
            crate::middleware::workspace_context::is_hosted(),
            std::env::var(MAX_TICKETS_ENV).ok().as_deref(),
        )
    })
}

/// The longest record an export may hold.
pub fn max_record_bytes() -> u64 {
    overrides()
        .max_record_bytes
        .unwrap_or(DEFAULT_MAX_RECORD_BYTES)
}

/// The bounds one job runs under, fixed when it is uploaded so every step
/// of it reads the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct JobLimits {
    pub upload_cap: u64,
    pub max_people: u64,
    /// A job uploaded before tickets were bounded takes the configured
    /// bound.
    #[serde(default = "max_tickets")]
    pub max_tickets: u64,
    /// The longest record (a JSONL line, or a JSON document such as the
    /// manifest) any read of the job's bundle or export takes.
    #[serde(default = "max_record_bytes")]
    pub max_record_bytes: u64,
}

impl JobLimits {
    pub fn configured() -> Self {
        Self {
            upload_cap: configured_upload_cap(),
            max_people: max_people(),
            max_tickets: max_tickets(),
            max_record_bytes: max_record_bytes(),
        }
    }

    pub fn max_people_bytes(&self) -> u64 {
        self.max_people.saturating_mul(BYTES_PER_PERSON)
    }
}

/// The refusal for an export with more people than an import may hold.
pub fn too_many_people(max: u64) -> Refused {
    Refused::new(
        "helpdesk_import_too_many_people",
        format!(
            "This export has more than {max} people and organisations, more than an import here takes. Contact support to move it."
        ),
    )
}

/// The refusal for an export with more tickets than an import may hold.
pub fn too_many_tickets(max: u64) -> Refused {
    Refused::new(
        "helpdesk_import_too_many_tickets",
        format!(
            "This export has more than {max} tickets, more than an import here takes. Contact support to move it."
        ),
    )
}

/// The refusal for an export with an id past [`MAX_SOURCE_ID_BYTES`].
pub fn id_too_long() -> Refused {
    Refused::new(
        "helpdesk_import_id_too_long",
        format!(
            "This export has a ticket or person whose id is longer than {MAX_SOURCE_ID_BYTES} bytes, which an import here doesn't take."
        ),
    )
}

/// What an upload of at most `cap` may unpack to.
pub fn unpack_budget(cap: u64) -> u64 {
    cap.saturating_mul(UNPACK_FACTOR)
}

/// What the files a run downloads may come to.
pub fn file_budget(cap: u64) -> u64 {
    unpack_budget(cap)
}

/// How a bundle zip or an export zip is opened.
pub fn archive_options(cap: u64) -> ArchiveOptions {
    archive_options_within(cap, unpack_budget(cap))
}

/// [`archive_options`], reading at most `total` bytes in all: what was
/// reserved for this unpack ([`reserve`]), so a zip whose real size is
/// past what its headers declare stops there.
pub fn archive_options_within(cap: u64, total: u64) -> ArchiveOptions {
    let total = total.min(unpack_budget(cap));
    ArchiveOptions::single(ArchiveLimits {
        max_entries: MAX_ENTRIES,
        max_entry_bytes: total,
        max_total_bytes: total,
        max_ratio: MAX_RATIO,
        ratio_floor_bytes: 1024 * 1024,
        max_depth: 8,
        max_segment_bytes: 255,
    })
}

/// Free bytes on the volume holding `path`.
pub fn free_bytes(path: &Path) -> std::io::Result<u64> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let c = std::ffi::CString::new(path.as_os_str().as_bytes())
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e))?;
        let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
        // SAFETY: `c` is a valid NUL-terminated path and `stat` a valid
        // out-pointer for the duration of the call.
        if unsafe { libc::statvfs(c.as_ptr(), &mut stat) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        #[allow(clippy::unnecessary_cast)]
        Ok((stat.f_bavail as u64).saturating_mul(stat.f_frsize as u64))
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        Ok(u64::MAX)
    }
}

static RESERVED: std::sync::Mutex<u64> = std::sync::Mutex::new(0);

/// Disk this process has promised to unpacks and downloads still running,
/// released when dropped.
#[derive(Debug)]
pub struct Reservation {
    bytes: u64,
    pool: &'static std::sync::Mutex<u64>,
}

impl Reservation {
    pub fn bytes(&self) -> u64 {
        self.bytes
    }
}

impl Drop for Reservation {
    fn drop(&mut self) {
        if let Ok(mut reserved) = self.pool.lock() {
            *reserved = reserved.saturating_sub(self.bytes);
        }
    }
}

/// Reserve `need` bytes on `path`'s volume, beside what every other unpack
/// and download in this process (any workspace) holds, or refuse. The one
/// way an import claims disk.
pub fn reserve(path: &Path, need: u64) -> Result<Reservation, Refused> {
    reserve_in(&RESERVED, need, || free_bytes(path))
}

fn reserve_in(
    pool: &'static std::sync::Mutex<u64>,
    need: u64,
    free: impl FnOnce() -> std::io::Result<u64>,
) -> Result<Reservation, Refused> {
    let mut reserved = pool.lock().map_err(|_| no_room())?;
    let free = free().map_err(|e| {
        tracing::warn!(error = %e, "couldn't read free disk space for a helpdesk import");
        no_room()
    })?;
    let promised = reserved.saturating_add(need).saturating_add(DISK_HEADROOM);
    if free < promised {
        return Err(no_room());
    }
    *reserved += need;
    Ok(Reservation { bytes: need, pool })
}

/// Refused unless `path`'s volume has room for `need` bytes and the
/// headroom besides.
pub fn ensure_room(path: &Path, need: u64) -> Result<(), Refused> {
    let free = free_bytes(path).map_err(|e| {
        tracing::warn!(error = %e, "couldn't read free disk space for a helpdesk import");
        no_room()
    })?;
    if free < need.saturating_add(DISK_HEADROOM) {
        return Err(no_room());
    }
    Ok(())
}

fn no_room() -> Refused {
    Refused::new(
        "helpdesk_import_no_room",
        "The server hasn't the disk space to unpack this import now. Try again later, or ask your administrator.",
    )
}

/// Memory-heavy helpdesk steps (a survey, a check, a run) this process
/// runs at once, across every workspace. Unset,
/// [`DEFAULT_CONCURRENT_STEPS`].
pub const CONCURRENT_STEPS_ENV: &str = "HELPDESK_IMPORT_CONCURRENT_STEPS";

/// Two at once: each holds at most its bounds' worth of ids in memory.
pub const DEFAULT_CONCURRENT_STEPS: usize = 2;

/// The slots memory-heavy steps take, one each, for as long as they run.
/// Process-wide ([`StepSlots::global`]); a test makes its own.
#[derive(Clone)]
pub struct StepSlots(std::sync::Arc<tokio::sync::Semaphore>);

/// A step's slot, given back when dropped.
#[derive(Debug)]
pub struct StepSlot(#[allow(dead_code)] tokio::sync::OwnedSemaphorePermit);

impl StepSlots {
    pub fn new(slots: usize) -> Self {
        Self(std::sync::Arc::new(tokio::sync::Semaphore::new(slots)))
    }

    /// This process's slots, [`CONCURRENT_STEPS_ENV`] of them.
    pub fn global() -> Self {
        static GLOBAL: std::sync::OnceLock<StepSlots> = std::sync::OnceLock::new();
        GLOBAL
            .get_or_init(|| {
                let slots = std::env::var(CONCURRENT_STEPS_ENV)
                    .ok()
                    .and_then(|v| v.trim().parse::<usize>().ok())
                    .filter(|n| *n > 0)
                    .unwrap_or(DEFAULT_CONCURRENT_STEPS);
                StepSlots::new(slots)
            })
            .clone()
    }

    /// A slot, or the refusal naming why there is none: the server is
    /// running as many import steps as it takes at once.
    pub fn take(&self) -> Result<StepSlot, Refused> {
        self.0
            .clone()
            .try_acquire_owned()
            .map(StepSlot)
            .map_err(|_| server_busy())
    }
}

/// The refusal when every slot is taken.
pub fn server_busy() -> Refused {
    Refused::new(
        "helpdesk_import_server_busy",
        "The server is running as many helpdesk import steps as it takes at once, for other workspaces or this one. Try again in a few minutes.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_deployment_has_a_bound_and_only_a_size_changes_it() {
        assert_eq!(upload_cap(true, None), HOSTED_UPLOAD_CAP);
        assert_eq!(upload_cap(false, None), SELF_HOSTED_UPLOAD_CAP);
        assert_eq!(upload_cap(true, Some("1048576")), 1_048_576);
        assert_eq!(upload_cap(false, Some("5000")), 5000);
        for lifts_nothing in ["0", "unlimited", "lots", " "] {
            assert_eq!(
                upload_cap(false, Some(lifts_nothing)),
                SELF_HOSTED_UPLOAD_CAP
            );
            assert_eq!(upload_cap(true, Some(lifts_nothing)), HOSTED_UPLOAD_CAP);
        }
    }

    #[test]
    fn tickets_are_bounded_everywhere_and_only_a_count_changes_it() {
        assert_eq!(tickets_bound(true, None), HOSTED_MAX_TICKETS);
        assert_eq!(tickets_bound(false, None), SELF_HOSTED_MAX_TICKETS);
        assert_eq!(tickets_bound(false, Some("5000000")), 5_000_000);
        for lifts_nothing in ["0", "unlimited", " "] {
            assert_eq!(tickets_bound(true, Some(lifts_nothing)), HOSTED_MAX_TICKETS);
        }
        let old: JobLimits =
            serde_json::from_value(serde_json::json!({"upload_cap": 1, "max_people": 2}))
                .expect("a job from before the ticket bound");
        assert_eq!(old.max_tickets, max_tickets());
        assert_eq!(old.max_record_bytes, max_record_bytes());
    }

    #[test]
    fn steps_past_the_slots_are_refused_until_one_ends() {
        let slots = StepSlots::new(2);
        let first = slots.take().expect("first");
        let _second = slots.take().expect("second");
        let refused = slots.take().unwrap_err();
        assert_eq!(refused.code, "helpdesk_import_server_busy");
        assert!(refused.message.contains("as many helpdesk import steps"));
        drop(first);
        slots.take().expect("a slot again once one ends");
    }

    #[test]
    fn an_upload_unpacks_to_a_bounded_size() {
        let o = archive_options(SELF_HOSTED_UPLOAD_CAP);
        assert_eq!(o.limits.max_total_bytes, 80 * GIB);
        assert_eq!(o.limits.max_entries, MAX_ENTRIES);
        assert_eq!(o.limits.max_ratio, MAX_RATIO);
        assert_eq!(file_budget(HOSTED_UPLOAD_CAP), 8 * GIB);
    }

    #[test]
    fn reservations_add_up_across_unpacks_and_free_when_done() {
        // A fixed volume and its own pool, so neither the runner's live free
        // space nor other tests' reservations move the numbers.
        static POOL: std::sync::Mutex<u64> = std::sync::Mutex::new(0);
        let free = DISK_HEADROOM + 10 * GIB;
        let fixed = || Ok(free);
        let half = 5 * GIB + 1;
        let first = reserve_in(&POOL, half, fixed).expect("first fits");
        assert!(
            reserve_in(&POOL, half, fixed).is_err(),
            "the second doesn't fit beside it"
        );
        drop(first);
        let again = reserve_in(&POOL, half, fixed).expect("room again once released");
        assert_eq!(again.bytes(), half);
        assert!(
            reserve_in(&POOL, 1, || Err(std::io::Error::other("unreadable"))).is_err(),
            "a volume that can't be read is refused"
        );
    }

    #[test]
    fn extraction_stops_at_what_was_reserved() {
        let o = archive_options_within(SELF_HOSTED_UPLOAD_CAP, 1024);
        assert_eq!(o.limits.max_total_bytes, 1024);
        let o = archive_options_within(1024, u64::MAX);
        assert_eq!(o.limits.max_total_bytes, 4096, "never past the budget");
    }

    #[test]
    fn the_room_check_reads_the_volume() {
        let dir = tempfile::tempdir().expect("dir");
        assert!(free_bytes(dir.path()).expect("free") > 0);
        assert!(ensure_room(dir.path(), u64::MAX / 2).is_err());
        assert!(ensure_room(dir.path(), 1).is_ok());
    }
}
