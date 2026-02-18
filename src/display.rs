use std::os::unix::fs::MetadataExt;

use crate::cli::Args;
use crate::entry::EntryInfo;
use crate::format;

pub fn print_entries(entries: &[EntryInfo], args: &Args) {
    if args.long {
        print_long(entries, args);
    } else {
        print_simple(entries);
    }
}

fn print_simple(entries: &[EntryInfo]) {
    for entry in entries {
        println!("{}", entry.name);
    }
}

fn print_long(entries: &[EntryInfo], args: &Args) {
    // Calculate total blocks (512-byte blocks, displayed as 1K blocks like ls)
    let total_blocks: u64 = entries.iter().map(|e| e.metadata.blocks()).sum();
    println!("total {}", total_blocks / 2);

    // Pre-calculate column widths for alignment
    let max_nlink = entries
        .iter()
        .map(|e| e.metadata.nlink().to_string().len())
        .max()
        .unwrap_or(1);

    let users: Vec<String> = entries
        .iter()
        .map(|e| format::format_user(e.metadata.uid()))
        .collect();
    let groups: Vec<String> = entries
        .iter()
        .map(|e| format::format_group(e.metadata.gid()))
        .collect();

    let max_user = users.iter().map(|u| u.len()).max().unwrap_or(1);
    let max_group = groups.iter().map(|g| g.len()).max().unwrap_or(1);

    let sizes: Vec<String> = if args.human_readable {
        entries
            .iter()
            .map(|e| format::format_size_human(e.metadata.size()))
            .collect()
    } else {
        entries
            .iter()
            .map(|e| e.metadata.size().to_string())
            .collect()
    };
    let max_size = sizes.iter().map(|s| s.len()).max().unwrap_or(1);

    for (i, entry) in entries.iter().enumerate() {
        let perms = format::format_permissions(&entry.metadata);
        let nlink = entry.metadata.nlink();
        let timestamp = format::format_timestamp(entry.metadata.mtime());

        let name_display = if entry.metadata.is_symlink() {
            match std::fs::read_link(&entry.path) {
                Ok(target) => format!("{} -> {}", entry.name, target.display()),
                Err(_) => entry.name.clone(),
            }
        } else {
            entry.name.clone()
        };

        println!(
            "{} {:>nlink_w$} {:<user_w$} {:<group_w$} {:>size_w$} {} {}",
            perms,
            nlink,
            users[i],
            groups[i],
            sizes[i],
            timestamp,
            name_display,
            nlink_w = max_nlink,
            user_w = max_user,
            group_w = max_group,
            size_w = max_size,
        );
    }
}
