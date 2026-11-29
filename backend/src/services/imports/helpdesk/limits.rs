//! How much disk a helpdesk import may use: the one place every bound on an
//! upload, an unpacked bundle, an export read and the files a run downloads
//! comes from. Nothing here is unlimited, self-hosted included; an operator
//! raises a bound by setting it.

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

/// The cap this process runs with.
pub fn configured_upload_cap() -> u64 {
    upload_cap(
        crate::middleware::workspace_context::is_hosted(),
        std::env::var(MAX_UPLOAD_ENV).ok().as_deref(),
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
    let total = unpack_budget(cap);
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
    fn an_upload_unpacks_to_a_bounded_size() {
        let o = archive_options(SELF_HOSTED_UPLOAD_CAP);
        assert_eq!(o.limits.max_total_bytes, 80 * GIB);
        assert_eq!(o.limits.max_entries, MAX_ENTRIES);
        assert_eq!(o.limits.max_ratio, MAX_RATIO);
        assert_eq!(file_budget(HOSTED_UPLOAD_CAP), 8 * GIB);
    }

    #[test]
    fn the_room_check_reads_the_volume() {
        let dir = tempfile::tempdir().expect("dir");
        assert!(free_bytes(dir.path()).expect("free") > 0);
        assert!(ensure_room(dir.path(), u64::MAX / 2).is_err());
        assert!(ensure_room(dir.path(), 1).is_ok());
    }
}
