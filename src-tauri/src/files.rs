//! File activity on USB drives: what was written to, deleted from or renamed
//! on a connected USB disk. The platform layer reports raw changes; this module
//! merges bursts (a copy fires many "modified" events) into one line per file.
//!
//! Windows only reports changes *on* the drive, so copying a file *from* the
//! USB disk to the PC (a read) cannot be seen without a kernel driver.

use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::events::csv_cell;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(any(windows, usblens_check)), allow(dead_code))]
pub enum RawAction {
    Added,
    Removed,
    Modified,
    /// `old_path` -> `path`
    Renamed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawChange {
    pub action: RawAction,
    /// Full path, e.g. `E:\docs\a.txt`
    pub path: String,
    pub old_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct FileEvent {
    /// RFC 3339, UTC
    pub at: String,
    /// "added" | "modified" | "removed" | "renamed"
    pub action: String,
    pub path: String,
    pub old_path: Option<String>,
    pub size: Option<u64>,
    pub is_dir: bool,
    /// "E:"
    pub drive: String,
    pub instance_id: String,
    pub device_name: String,
    pub user: String,
}

/// Folders that change on their own or belong to UsbLens' disk test.
pub fn ignored(path: &str) -> bool {
    let p = path.to_ascii_lowercase();
    p.contains("\\system volume information")
        || p.contains("\\$recycle.bin")
        || p.contains(&format!("\\{}", crate::disktest::TEST_DIR.to_ascii_lowercase()))
        || p.contains("/system volume information")
        || p.contains(&format!("/{}", crate::disktest::TEST_DIR.to_ascii_lowercase()))
}

/// Merge a burst of raw changes into one entry per file, in first-seen order.
///
/// * added + modified… -> added
/// * added + removed   -> nothing (a temporary file)
/// * removed + added   -> modified (a file was replaced)
/// * added + renamed   -> added under the new name
pub fn coalesce(raw: &[RawChange]) -> Vec<RawChange> {
    let mut order: Vec<String> = Vec::new();
    let mut map: HashMap<String, RawChange> = HashMap::new();

    let put = |order: &mut Vec<String>, map: &mut HashMap<String, RawChange>, c: RawChange| {
        if !map.contains_key(&c.path) {
            order.push(c.path.clone());
        }
        map.insert(c.path.clone(), c);
    };

    for c in raw {
        if ignored(&c.path) {
            continue;
        }
        let prev = map.get(&c.path).map(|p| p.action);
        match c.action {
            RawAction::Added => {
                let action = if prev == Some(RawAction::Removed) { RawAction::Modified } else { RawAction::Added };
                put(&mut order, &mut map, RawChange { action, ..c.clone() });
            }
            RawAction::Modified => match prev {
                Some(RawAction::Added) | Some(RawAction::Renamed) | Some(RawAction::Modified) => {}
                _ => put(&mut order, &mut map, c.clone()),
            },
            RawAction::Removed => {
                if prev == Some(RawAction::Added) {
                    map.remove(&c.path);
                } else {
                    put(&mut order, &mut map, RawChange { old_path: None, ..c.clone() });
                }
            }
            RawAction::Renamed => {
                let old = c.old_path.clone().unwrap_or_default();
                match map.get(&old).map(|p| p.action) {
                    Some(RawAction::Added) => {
                        map.remove(&old);
                        put(&mut order, &mut map, RawChange { action: RawAction::Added, path: c.path.clone(), old_path: None });
                    }
                    Some(RawAction::Renamed) => {
                        // a -> b -> c: report a -> c
                        let first = map.remove(&old).and_then(|p| p.old_path);
                        put(&mut order, &mut map, RawChange { old_path: first, ..c.clone() });
                    }
                    _ => {
                        map.remove(&old);
                        put(&mut order, &mut map, c.clone());
                    }
                }
            }
        }
    }
    order.into_iter().filter_map(|p| map.remove(&p)).collect()
}

/// Turn merged changes into log entries (looks at the file for size / folder).
pub fn to_events(changes: Vec<RawChange>, at: &str, drive: &str, instance_id: &str, device_name: &str, user: &str) -> Vec<FileEvent> {
    changes
        .into_iter()
        .filter_map(|c| {
            let meta = if c.action == RawAction::Removed { None } else { std::fs::metadata(Path::new(&c.path)).ok() };
            let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
            // A folder "changes" whenever something inside it does; the child is logged instead.
            if is_dir && c.action == RawAction::Modified {
                return None;
            }
            let action = match c.action {
                RawAction::Added => "added",
                RawAction::Removed => "removed",
                RawAction::Modified => "modified",
                RawAction::Renamed => "renamed",
            };
            Some(FileEvent {
                at: at.into(),
                action: action.into(),
                path: c.path,
                old_path: c.old_path,
                size: meta.filter(|m| m.is_file()).map(|m| m.len()),
                is_dir,
                drive: drive.into(),
                instance_id: instance_id.into(),
                device_name: device_name.into(),
                user: user.into(),
            })
        })
        .collect()
}

pub fn to_csv(events: &[FileEvent], lang: &str) -> String {
    let tr = lang != "en";
    let head = if tr {
        ["Zaman (UTC)", "İşlem", "Dosya", "Eski ad", "Boyut (bayt)", "Klasör", "Sürücü", "Cihaz", "Kullanıcı", "Instance ID"]
    } else {
        ["Time (UTC)", "Action", "File", "Old name", "Size (bytes)", "Folder", "Drive", "Device", "User", "Instance ID"]
    };
    let mut out = String::from("\u{feff}");
    out.push_str(&head.iter().map(|h| csv_cell(h)).collect::<Vec<_>>().join(","));
    out.push_str("\r\n");
    for e in events {
        let action = match (e.action.as_str(), tr) {
            ("added", true) => "Eklendi",
            ("modified", true) => "Değiştirildi",
            ("removed", true) => "Silindi",
            ("renamed", true) => "Yeniden adlandırıldı",
            ("added", false) => "Added",
            ("modified", false) => "Modified",
            ("removed", false) => "Deleted",
            ("renamed", false) => "Renamed",
            (a, _) => a,
        };
        let size = e.size.map(|s| s.to_string()).unwrap_or_default();
        let row = [
            e.at.as_str(),
            action,
            e.path.as_str(),
            e.old_path.as_deref().unwrap_or(""),
            size.as_str(),
            if e.is_dir { if tr { "Evet" } else { "Yes" } } else { "" },
            e.drive.as_str(),
            e.device_name.as_str(),
            e.user.as_str(),
            e.instance_id.as_str(),
        ];
        out.push_str(&row.iter().map(|c| csv_cell(c)).collect::<Vec<_>>().join(","));
        out.push_str("\r\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(action: RawAction, path: &str) -> RawChange {
        RawChange { action, path: path.into(), old_path: None }
    }
    fn r(old: &str, new: &str) -> RawChange {
        RawChange { action: RawAction::Renamed, path: new.into(), old_path: Some(old.into()) }
    }

    #[test]
    fn copy_burst_is_one_added_line() {
        let out = coalesce(&[
            c(RawAction::Added, "E:\\a.txt"),
            c(RawAction::Modified, "E:\\a.txt"),
            c(RawAction::Modified, "E:\\a.txt"),
            c(RawAction::Modified, "E:\\b.txt"),
            c(RawAction::Modified, "E:\\b.txt"),
        ]);
        assert_eq!(out, vec![c(RawAction::Added, "E:\\a.txt"), c(RawAction::Modified, "E:\\b.txt")]);
    }

    #[test]
    fn temp_files_vanish_and_replacements_are_modified() {
        let out = coalesce(&[
            c(RawAction::Added, "E:\\~$doc.docx"),
            c(RawAction::Removed, "E:\\~$doc.docx"),
            c(RawAction::Removed, "E:\\doc.docx"),
            c(RawAction::Added, "E:\\doc.docx"),
        ]);
        assert_eq!(out, vec![c(RawAction::Modified, "E:\\doc.docx")]);
    }

    #[test]
    fn renames() {
        // Browser-style download: create temp, rename to the final name.
        let out = coalesce(&[c(RawAction::Added, "E:\\x.part"), r("E:\\x.part", "E:\\x.zip")]);
        assert_eq!(out, vec![c(RawAction::Added, "E:\\x.zip")]);
        let out = coalesce(&[r("E:\\a", "E:\\b"), r("E:\\b", "E:\\c")]);
        assert_eq!(out, vec![r("E:\\a", "E:\\c")]);
    }

    #[test]
    fn ignores_system_folders() {
        let out = coalesce(&[
            c(RawAction::Modified, "E:\\System Volume Information\\IndexerVolumeGuid"),
            c(RawAction::Added, "E:\\UsbLens-test\\0001.bin"),
            c(RawAction::Added, "E:\\$RECYCLE.BIN\\S-1-5\\$R1.txt"),
        ]);
        assert!(out.is_empty());
    }

    #[test]
    fn events_and_csv() {
        let dir = std::env::temp_dir().join(format!("usblens-files-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("a.txt");
        std::fs::write(&f, b"hello").unwrap();
        let p = f.to_string_lossy().to_string();
        let d = dir.to_string_lossy().to_string();
        let ev = to_events(
            vec![c(RawAction::Added, &p), c(RawAction::Modified, &d), c(RawAction::Removed, "E:\\gone.txt")],
            "2026-12-11T12:00:00Z",
            "E:",
            "USB\\VID_1&PID_2\\3",
            "Kingston",
            "yunus",
        );
        assert_eq!(ev.len(), 2); // folder "modified" is dropped
        assert_eq!(ev[0].size, Some(5));
        assert_eq!(ev[1].action, "removed");
        let csv = to_csv(&ev, "tr");
        assert!(csv.contains("Eklendi") && csv.contains("Silindi"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
