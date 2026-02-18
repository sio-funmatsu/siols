mod cli;
mod display;
mod entry;
mod format;
mod sort;

use clap::Parser;
use std::process;

use cli::Args;
use display::print_entries;
use entry::{EntryInfo, read_entries};
use sort::sort_entries;

fn list_dir(path: &str, args: &Args) -> Result<Vec<EntryInfo>, String> {
    let mut entries = read_entries(path, args.all)?;
    sort_entries(&mut entries, args);
    Ok(entries)
}

fn run(args: &Args) -> i32 {
    let mut exit_code = 0;
    let paths = &args.paths;

    // Classify paths
    let mut errors: Vec<String> = Vec::new();
    let mut files: Vec<EntryInfo> = Vec::new();
    let mut dirs: Vec<String> = Vec::new();

    for path in paths {
        match EntryInfo::from_path(path) {
            Err(_) => {
                errors.push(path.clone());
            }
            Ok(info) => {
                if info.is_dir() {
                    dirs.push(path.clone());
                } else {
                    files.push(info);
                }
            }
        }
    }

    // 1) Print errors for nonexistent paths
    for path in &errors {
        eprintln!("siols: cannot access '{}': No such file or directory", path);
        exit_code = 2;
    }

    // 2) Print files (sorted)
    sort_entries(&mut files, args);
    if !files.is_empty() {
        print_entries(&files, args);
    }

    // 3) Print directories
    let show_header = dirs.len() > 1 || !files.is_empty();
    for (i, dir) in dirs.iter().enumerate() {
        if show_header {
            if i > 0 || !files.is_empty() {
                println!();
            }
            println!("{}:", dir);
        }
        match list_dir(dir, args) {
            Ok(entries) => {
                print_entries(&entries, args);
                if args.recursive {
                    print_recursive_subdirs(&entries, args, &mut exit_code);
                }
            }
            Err(e) => {
                eprintln!("siols: {}", e);
                if exit_code == 0 {
                    exit_code = 1;
                }
            }
        }
    }

    exit_code
}

fn print_recursive_subdirs(entries: &[EntryInfo], args: &Args, exit_code: &mut i32) {
    for entry in entries {
        if entry.is_dir() {
            let path_str = entry.path.to_string_lossy();
            println!("\n{}:", path_str);
            match list_dir(&path_str, args) {
                Ok(sub_entries) => {
                    print_entries(&sub_entries, args);
                    print_recursive_subdirs(&sub_entries, args, exit_code);
                }
                Err(e) => {
                    eprintln!("siols: {}", e);
                    if *exit_code == 0 {
                        *exit_code = 1;
                    }
                }
            }
        }
    }
}

fn main() {
    let args = Args::parse();
    let code = run(&args);
    process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use tempfile::TempDir;

    fn default_args() -> Args {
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

    #[test]
    fn test_hides_dotfiles() {
        let dir = TempDir::new().unwrap();
        File::create(dir.path().join("visible.txt")).unwrap();
        File::create(dir.path().join(".hidden")).unwrap();

        let args = default_args();
        let result = list_dir(dir.path().to_str().unwrap(), &args).unwrap();
        let names: Vec<&str> = result.iter().map(|e| e.name.as_str()).collect();
        assert!(names.contains(&"visible.txt"));
        assert!(!names.contains(&".hidden"));
    }

    #[test]
    fn test_show_hidden() {
        let dir = TempDir::new().unwrap();
        File::create(dir.path().join("visible.txt")).unwrap();
        File::create(dir.path().join(".hidden")).unwrap();

        let mut args = default_args();
        args.all = true;
        let result = list_dir(dir.path().to_str().unwrap(), &args).unwrap();
        let names: Vec<&str> = result.iter().map(|e| e.name.as_str()).collect();
        assert!(names.contains(&"visible.txt"));
        assert!(names.contains(&".hidden"));
    }

    #[test]
    fn test_sorted_case_insensitive() {
        let dir = TempDir::new().unwrap();
        File::create(dir.path().join("banana")).unwrap();
        File::create(dir.path().join("Apple")).unwrap();
        File::create(dir.path().join("cherry")).unwrap();

        let args = default_args();
        let result = list_dir(dir.path().to_str().unwrap(), &args).unwrap();
        let names: Vec<&str> = result.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["Apple", "banana", "cherry"]);
    }

    #[test]
    fn test_reverse_sort() {
        let dir = TempDir::new().unwrap();
        File::create(dir.path().join("alpha")).unwrap();
        File::create(dir.path().join("beta")).unwrap();
        File::create(dir.path().join("gamma")).unwrap();

        let mut args = default_args();
        args.reverse = true;
        let result = list_dir(dir.path().to_str().unwrap(), &args).unwrap();
        let names: Vec<&str> = result.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["gamma", "beta", "alpha"]);
    }

    #[test]
    fn test_nonexistent_dir() {
        let args = default_args();
        let result = list_dir("/nonexistent_path_12345", &args);
        assert!(result.is_err());
    }
}
