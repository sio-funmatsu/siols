use std::cmp::Ordering;
use std::os::unix::fs::MetadataExt;

use crate::cli::Args;
use crate::entry::EntryInfo;

/// Sort key for the entry name: strip leading dots and lowercase.
fn sort_key(name: &str) -> String {
    name.trim_start_matches('.').to_lowercase()
}

fn cmp_by_name(a: &EntryInfo, b: &EntryInfo) -> Ordering {
    sort_key(&a.name).cmp(&sort_key(&b.name))
}

pub fn sort_entries(entries: &mut [EntryInfo], args: &Args) {
    entries.sort_by(|a, b| {
        let primary = if args.time_sort {
            // Newer first (larger mtime first)
            b.metadata
                .mtime()
                .cmp(&a.metadata.mtime())
                .then_with(|| b.metadata.mtime_nsec().cmp(&a.metadata.mtime_nsec()))
        } else if args.size_sort {
            // Larger first
            b.metadata.size().cmp(&a.metadata.size())
        } else {
            Ordering::Equal
        };

        // Tie-break with alphabetical order
        let cmp = primary.then_with(|| cmp_by_name(a, b));

        if args.reverse { cmp.reverse() } else { cmp }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;
    use tempfile::TempDir;

    fn make_args() -> Args {
        Args {
            all: false,
            long: false,
            recursive: false,
            reverse: false,
            time_sort: false,
            size_sort: false,
            human_readable: false,
            one_per_line: false,
            help: None,
            paths: vec![".".to_string()],
        }
    }

    fn make_entry(dir: &std::path::Path, name: &str) -> EntryInfo {
        EntryInfo::from_path(dir.join(name).to_str().unwrap()).unwrap()
    }

    #[test]
    fn test_alphabetical_sort() {
        let dir = TempDir::new().unwrap();
        File::create(dir.path().join("cherry")).unwrap();
        File::create(dir.path().join("apple")).unwrap();
        File::create(dir.path().join("banana")).unwrap();

        let mut entries = vec![
            make_entry(dir.path(), "cherry"),
            make_entry(dir.path(), "apple"),
            make_entry(dir.path(), "banana"),
        ];

        let args = make_args();
        sort_entries(&mut entries, &args);
        let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["apple", "banana", "cherry"]);
    }

    #[test]
    fn test_dotfiles_sort_ignoring_dot() {
        let dir = TempDir::new().unwrap();
        File::create(dir.path().join(".beta")).unwrap();
        File::create(dir.path().join("alpha")).unwrap();
        File::create(dir.path().join("gamma")).unwrap();

        let mut entries = vec![
            make_entry(dir.path(), ".beta"),
            make_entry(dir.path(), "alpha"),
            make_entry(dir.path(), "gamma"),
        ];

        let args = make_args();
        sort_entries(&mut entries, &args);
        let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["alpha", ".beta", "gamma"]);
    }

    #[test]
    fn test_size_sort() {
        let dir = TempDir::new().unwrap();

        // Create files of different sizes
        let mut f1 = File::create(dir.path().join("small")).unwrap();
        f1.write_all(b"a").unwrap();

        let mut f2 = File::create(dir.path().join("large")).unwrap();
        f2.write_all(&[b'x'; 1000]).unwrap();

        let mut f3 = File::create(dir.path().join("medium")).unwrap();
        f3.write_all(&[b'y'; 100]).unwrap();

        let mut entries = vec![
            make_entry(dir.path(), "small"),
            make_entry(dir.path(), "large"),
            make_entry(dir.path(), "medium"),
        ];

        let mut args = make_args();
        args.size_sort = true;
        sort_entries(&mut entries, &args);
        let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["large", "medium", "small"]);
    }

    #[test]
    fn test_time_sort() {
        use filetime::FileTime;

        let dir = TempDir::new().unwrap();
        File::create(dir.path().join("old")).unwrap();
        File::create(dir.path().join("new")).unwrap();
        File::create(dir.path().join("mid")).unwrap();

        // Set specific mtimes
        filetime::set_file_mtime(dir.path().join("old"), FileTime::from_unix_time(1000, 0))
            .unwrap();
        filetime::set_file_mtime(dir.path().join("new"), FileTime::from_unix_time(3000, 0))
            .unwrap();
        filetime::set_file_mtime(dir.path().join("mid"), FileTime::from_unix_time(2000, 0))
            .unwrap();

        let mut entries = vec![
            make_entry(dir.path(), "old"),
            make_entry(dir.path(), "new"),
            make_entry(dir.path(), "mid"),
        ];

        let mut args = make_args();
        args.time_sort = true;
        sort_entries(&mut entries, &args);
        let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["new", "mid", "old"]);
    }

    #[test]
    fn test_reverse_sort() {
        let dir = TempDir::new().unwrap();
        File::create(dir.path().join("alpha")).unwrap();
        File::create(dir.path().join("beta")).unwrap();
        File::create(dir.path().join("gamma")).unwrap();

        let mut entries = vec![
            make_entry(dir.path(), "alpha"),
            make_entry(dir.path(), "beta"),
            make_entry(dir.path(), "gamma"),
        ];

        let mut args = make_args();
        args.reverse = true;
        sort_entries(&mut entries, &args);
        let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["gamma", "beta", "alpha"]);
    }

    #[test]
    fn test_size_sort_tiebreak() {
        let dir = TempDir::new().unwrap();

        // Two files of same size
        let mut f1 = File::create(dir.path().join("beta")).unwrap();
        f1.write_all(b"ab").unwrap();
        let mut f2 = File::create(dir.path().join("alpha")).unwrap();
        f2.write_all(b"cd").unwrap();

        let mut entries = vec![
            make_entry(dir.path(), "beta"),
            make_entry(dir.path(), "alpha"),
        ];

        let mut args = make_args();
        args.size_sort = true;
        sort_entries(&mut entries, &args);
        let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        // Same size → alphabetical tiebreak
        assert_eq!(names, vec!["alpha", "beta"]);
    }
}
