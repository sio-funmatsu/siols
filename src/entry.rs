use std::fs::{self, Metadata};
use std::path::PathBuf;

#[derive(Debug)]
pub struct EntryInfo {
    pub name: String,
    pub path: PathBuf,
    pub metadata: Metadata,
}

impl EntryInfo {
    pub fn from_dir_entry(entry: &fs::DirEntry) -> Result<Self, String> {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path)
            .map_err(|e| format!("cannot read metadata for '{}': {}", path.display(), e))?;
        Ok(EntryInfo {
            name,
            path,
            metadata,
        })
    }

    pub fn from_path(path: &str) -> Result<Self, String> {
        let pb = PathBuf::from(path);
        let metadata =
            fs::symlink_metadata(&pb).map_err(|e| format!("cannot access '{}': {}", path, e))?;
        let name = pb
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string());
        Ok(EntryInfo {
            name,
            path: pb,
            metadata,
        })
    }

    pub fn is_dir(&self) -> bool {
        self.metadata.is_dir()
    }
}

pub fn read_entries(path: &str, show_hidden: bool) -> Result<Vec<EntryInfo>, String> {
    let entries = fs::read_dir(path).map_err(|e| format!("cannot access '{}': {}", path, e))?;

    let mut result: Vec<EntryInfo> = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("error reading entry: {}", e))?;
        match EntryInfo::from_dir_entry(&entry) {
            Ok(info) => {
                if show_hidden || !info.name.starts_with('.') {
                    result.push(info);
                }
            }
            Err(e) => {
                eprintln!("siols: {}", e);
            }
        }
    }

    Ok(result)
}
