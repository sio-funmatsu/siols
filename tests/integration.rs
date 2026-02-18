use std::fs::{self, File};
use std::process::Command;
use tempfile::TempDir;

fn siols_cmd() -> Command {
    Command::new(env!("CARGO_BIN_EXE_siols"))
}

#[test]
fn test_list_current_dir() {
    let dir = TempDir::new().unwrap();
    File::create(dir.path().join("test")).unwrap();
    let output = siols_cmd().current_dir(dir.path()).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("test"));
}

#[test]
fn test_list_specific_dir() {
    let dir = TempDir::new().unwrap();
    File::create(dir.path().join("alpha")).unwrap();
    File::create(dir.path().join("beta")).unwrap();

    let output = siols_cmd()
        .arg(dir.path().to_str().unwrap())
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines, vec!["alpha", "beta"]);
}

#[test]
fn test_list_file_argument() {
    let dir = TempDir::new().unwrap();
    let file_path = dir.path().join("myfile.txt");
    File::create(&file_path).unwrap();

    let output = siols_cmd()
        .arg(file_path.to_str().unwrap())
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("myfile.txt"));
}

#[test]
fn test_nonexistent_path() {
    let output = siols_cmd().arg("/nonexistent_path_12345").output().unwrap();

    assert!(!output.status.success());
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("cannot access"));
}

#[test]
fn test_multiple_dirs_show_headers() {
    let dir1 = TempDir::new().unwrap();
    let dir2 = TempDir::new().unwrap();
    File::create(dir1.path().join("file1")).unwrap();
    File::create(dir2.path().join("file2")).unwrap();

    let output = siols_cmd()
        .arg(dir1.path().to_str().unwrap())
        .arg(dir2.path().to_str().unwrap())
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains(&format!("{}:", dir1.path().display())));
    assert!(stdout.contains(&format!("{}:", dir2.path().display())));
}

#[test]
fn test_dotfiles_hidden_by_default() {
    let dir = TempDir::new().unwrap();
    File::create(dir.path().join("visible")).unwrap();
    File::create(dir.path().join(".hidden")).unwrap();

    let output = siols_cmd()
        .arg(dir.path().to_str().unwrap())
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("visible"));
    assert!(!stdout.contains(".hidden"));
}

#[test]
fn test_mixed_files_and_dirs() {
    let dir = TempDir::new().unwrap();
    let file_path = dir.path().join("standalone.txt");
    File::create(&file_path).unwrap();

    let subdir = dir.path().join("subdir");
    fs::create_dir(&subdir).unwrap();
    File::create(subdir.join("inner.txt")).unwrap();

    let output = siols_cmd()
        .arg(file_path.to_str().unwrap())
        .arg(subdir.to_str().unwrap())
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    // File is printed first, then directory with header
    assert!(stdout.contains("standalone.txt"));
    assert!(stdout.contains("inner.txt"));
}

#[test]
fn test_all_flag_shows_hidden() {
    let dir = TempDir::new().unwrap();
    File::create(dir.path().join("visible")).unwrap();
    File::create(dir.path().join(".hidden")).unwrap();

    let output = siols_cmd()
        .arg("-a")
        .arg(dir.path().to_str().unwrap())
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("visible"));
    assert!(stdout.contains(".hidden"));
}

#[test]
fn test_recursive_flag() {
    let dir = TempDir::new().unwrap();
    File::create(dir.path().join("top.txt")).unwrap();
    let subdir = dir.path().join("sub");
    fs::create_dir(&subdir).unwrap();
    File::create(subdir.join("nested.txt")).unwrap();

    let output = siols_cmd()
        .arg("-R")
        .arg(dir.path().to_str().unwrap())
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("top.txt"));
    assert!(stdout.contains("nested.txt"));
}

#[test]
fn test_long_format() {
    let dir = TempDir::new().unwrap();
    File::create(dir.path().join("myfile")).unwrap();

    let output = siols_cmd()
        .arg("-l")
        .arg(dir.path().to_str().unwrap())
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    // Should contain "total" line and permission string
    assert!(stdout.contains("total"));
    assert!(stdout.contains("myfile"));
    // Permission string pattern
    assert!(stdout.contains("rw"));
}

#[test]
fn test_long_human_readable() {
    let dir = TempDir::new().unwrap();
    let mut f = File::create(dir.path().join("bigfile")).unwrap();
    use std::io::Write;
    f.write_all(&[0u8; 2048]).unwrap();

    let output = siols_cmd()
        .arg("-lh")
        .arg(dir.path().to_str().unwrap())
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("2.0K") || stdout.contains("2K"));
}

#[test]
fn test_reverse_flag() {
    let dir = TempDir::new().unwrap();
    File::create(dir.path().join("alpha")).unwrap();
    File::create(dir.path().join("beta")).unwrap();
    File::create(dir.path().join("gamma")).unwrap();

    let output = siols_cmd()
        .arg("-r")
        .arg(dir.path().to_str().unwrap())
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines, vec!["gamma", "beta", "alpha"]);
}
