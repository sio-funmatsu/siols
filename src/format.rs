use std::fs::Metadata;
use std::os::unix::fs::MetadataExt;

use chrono::{DateTime, Local, Months};

/// Format file mode as permission string like `drwxr-xr-x`.
pub fn format_permissions(metadata: &Metadata) -> String {
    let mode = metadata.mode();
    let file_type = if metadata.is_dir() {
        'd'
    } else if metadata.is_symlink() {
        'l'
    } else if mode & 0o170000 == 0o060000 {
        'b' // block device
    } else if mode & 0o170000 == 0o020000 {
        'c' // character device
    } else if mode & 0o170000 == 0o010000 {
        'p' // FIFO
    } else if mode & 0o170000 == 0o140000 {
        's' // socket
    } else {
        '-'
    };

    let mut perms = String::with_capacity(10);
    perms.push(file_type);

    // Owner
    perms.push(if mode & 0o400 != 0 { 'r' } else { '-' });
    perms.push(if mode & 0o200 != 0 { 'w' } else { '-' });
    perms.push(match (mode & 0o100 != 0, mode & 0o4000 != 0) {
        (true, true) => 's',
        (false, true) => 'S',
        (true, false) => 'x',
        (false, false) => '-',
    });

    // Group
    perms.push(if mode & 0o040 != 0 { 'r' } else { '-' });
    perms.push(if mode & 0o020 != 0 { 'w' } else { '-' });
    perms.push(match (mode & 0o010 != 0, mode & 0o2000 != 0) {
        (true, true) => 's',
        (false, true) => 'S',
        (true, false) => 'x',
        (false, false) => '-',
    });

    // Other
    perms.push(if mode & 0o004 != 0 { 'r' } else { '-' });
    perms.push(if mode & 0o002 != 0 { 'w' } else { '-' });
    perms.push(match (mode & 0o001 != 0, mode & 0o1000 != 0) {
        (true, true) => 't',
        (false, true) => 'T',
        (true, false) => 'x',
        (false, false) => '-',
    });

    perms
}

/// Format byte size in human-readable form (1K, 234M, etc.).
pub fn format_size_human(size: u64) -> String {
    const UNITS: &[&str] = &["", "K", "M", "G", "T", "P"];
    let mut size = size as f64;
    for unit in UNITS {
        if size < 1024.0 {
            if unit.is_empty() {
                return format!("{}", size as u64);
            }
            if size < 10.0 {
                return format!("{:.1}{}", size, unit);
            }
            return format!("{}{}", size as u64, unit);
        }
        size /= 1024.0;
    }
    format!("{:.0}E", size)
}

/// Format timestamp in ls-style: "Mon DD HH:MM" if within 6 months, "Mon DD  YYYY" otherwise.
pub fn format_timestamp(mtime: i64) -> String {
    let dt: DateTime<Local> = DateTime::from_timestamp(mtime, 0)
        .unwrap_or_default()
        .with_timezone(&Local);

    let now = Local::now();
    let six_months_ago = now.checked_sub_months(Months::new(6)).unwrap_or(now);

    if dt >= six_months_ago && dt <= now {
        dt.format("%b %e %H:%M").to_string()
    } else {
        dt.format("%b %e  %Y").to_string()
    }
}

/// Resolve uid to username.
pub fn format_user(uid: u32) -> String {
    uzers::get_user_by_uid(uid)
        .map(|u| u.name().to_string_lossy().into_owned())
        .unwrap_or_else(|| uid.to_string())
}

/// Resolve gid to group name.
pub fn format_group(gid: u32) -> String {
    uzers::get_group_by_gid(gid)
        .map(|g| g.name().to_string_lossy().into_owned())
        .unwrap_or_else(|| gid.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_size_human_bytes() {
        assert_eq!(format_size_human(0), "0");
        assert_eq!(format_size_human(512), "512");
        assert_eq!(format_size_human(1023), "1023");
    }

    #[test]
    fn test_format_size_human_kilo() {
        assert_eq!(format_size_human(1024), "1.0K");
        assert_eq!(format_size_human(1536), "1.5K");
        assert_eq!(format_size_human(10240), "10K");
    }

    #[test]
    fn test_format_size_human_mega() {
        assert_eq!(format_size_human(1048576), "1.0M");
        assert_eq!(format_size_human(234 * 1048576), "234M");
    }

    #[test]
    fn test_format_permissions_regular_file() {
        let meta = std::fs::symlink_metadata("/bin/ls").unwrap();
        let perms = format_permissions(&meta);
        assert_eq!(perms.len(), 10);
        assert!(perms.starts_with('-') || perms.starts_with('l'));
    }

    #[test]
    fn test_format_permissions_directory() {
        let meta = std::fs::symlink_metadata("/tmp").unwrap();
        let perms = format_permissions(&meta);
        assert!(perms.starts_with('d'));
    }

    #[test]
    fn test_format_timestamp_recent() {
        let now = Local::now().timestamp();
        let result = format_timestamp(now);
        // Should contain time (HH:MM pattern)
        assert!(
            result.contains(':'),
            "Recent timestamp should have HH:MM: {}",
            result
        );
    }

    #[test]
    fn test_format_timestamp_old() {
        // A date from 2020
        let result = format_timestamp(1577836800);
        // Should contain a year
        assert!(
            result.contains("2020"),
            "Old timestamp should have year: {}",
            result
        );
    }
}
