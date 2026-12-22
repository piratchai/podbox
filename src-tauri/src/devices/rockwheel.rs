// PodBox — RockWheel diagnostics
//
// RockWheel is the Rockbox-based firmware this app manages iPods with. It keeps
// its logs in `.rockbox/` at the root of the iPod's volume. RockWheel's own
// "Send Logs…" collects `health.log`, `crash.log`, `accessory.log` and
// `drive.txt`, each capped at 1 MB (RockWheel, docs/advanced.md,
// "Diagnostics and troubleshooting").
//
// Nothing is written while the iPod is in use: `health.log` and `accessory.log`
// are written when the iPod connects over USB and at a clean power-off, and
// `crash.log` is written by the *next* start after a crash or freeze. A volume
// that has never been connected therefore shows the folder but no logs.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Folder RockWheel writes to, at the volume root.
pub const ROCKBOX_DIR: &str = ".rockbox";

/// The log files RockWheel's "Send Logs…" collects, in the order it sends them.
pub const LOG_FILES: &[&str] = &["health.log", "crash.log", "accessory.log", "drive.txt"];

/// Copies RockWheel rotates in once a log reaches its size limit
/// (`crash.log` at 16 KB, `health.log` and `accessory.log` at 64 KB).
pub const LOG_OLD_FILES: &[&str] = &["health.old.log", "crash.old.log", "accessory.old.log"];

/// The cap RockWheel's own "Send Logs…" puts on each file: 1 MB.
pub const MAX_LOG_BYTES: u64 = 1024 * 1024;

/// One log file read off a RockWheel volume.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RockwheelLog {
    /// File name as it appears in `.rockbox`, e.g. `"crash.log"`.
    pub name: String,
    /// Size of the file on disk, before any cap.
    pub bytes: u64,
    /// Number of lines in `text`.
    pub lines: usize,
    /// True when the file was longer than [`MAX_LOG_BYTES`] and was capped.
    pub truncated: bool,
    /// True when this is a rotated copy such as `crash.old.log`.
    pub rotated: bool,
    /// The file's text, capped at [`MAX_LOG_BYTES`] and cut on a line boundary.
    pub text: String,
}

/// What PodBox found in a mounted iPod's `.rockbox` folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RockwheelInstall {
    /// The mounted volume the logs came from.
    pub volume_root: PathBuf,
    /// The `.rockbox` folder itself.
    pub rockbox_dir: PathBuf,
    /// RockWheel's version, taken from `crash.log` or a log's `---` header.
    pub version: Option<String>,
    /// The logs that are present, in [`LOG_FILES`] order, then rotated copies.
    pub logs: Vec<RockwheelLog>,
    /// Entries of [`LOG_FILES`] the volume does not have.
    pub missing: Vec<String>,
}

/// The `.rockbox` folder of the volume at `volume_root`.
pub fn rockbox_dir(volume_root: impl AsRef<Path>) -> PathBuf {
    volume_root.as_ref().join(ROCKBOX_DIR)
}

/// True when `volume_root` holds a `.rockbox` folder, i.e. the iPod is running
/// RockWheel (or another Rockbox build) rather than Apple's firmware.
pub fn is_rockwheel(volume_root: impl AsRef<Path>) -> bool {
    rockbox_dir(volume_root).is_dir()
}

/// Read every RockWheel log off a mounted volume.
///
/// Errors when there is no `.rockbox` folder, so a volume on Apple's firmware
/// is distinguishable from a RockWheel volume whose logs have not been written
/// yet — the latter reports an empty `logs` and all of `LOG_FILES` as missing.
pub fn inspect(volume_root: impl AsRef<Path>) -> Result<RockwheelInstall, String> {
    let volume_root = volume_root.as_ref().to_path_buf();
    let dir = rockbox_dir(&volume_root);

    if !dir.is_dir() {
        return Err(format!(
            "No '{}' folder at '{}': this iPod is not running RockWheel",
            ROCKBOX_DIR,
            volume_root.display()
        ));
    }

    let mut logs = Vec::new();
    let mut missing = Vec::new();

    for name in LOG_FILES {
        match read_log(&dir, name, false) {
            Ok(Some(log)) => logs.push(log),
            Ok(None) => missing.push((*name).to_string()),
            Err(e) => return Err(e),
        }
    }

    for name in LOG_OLD_FILES {
        if let Some(log) = read_log(&dir, name, true)? {
            logs.push(log);
        }
    }

    let version = find_version(&logs);

    Ok(RockwheelInstall {
        volume_root,
        rockbox_dir: dir,
        version,
        logs,
        missing,
    })
}

/// Tauri command: read every RockWheel log off a mounted volume.
#[tauri::command]
pub fn rockwheel_logs(volume_root: String) -> Result<RockwheelInstall, String> {
    inspect(volume_root)
}

/// Read one log, or `Ok(None)` when the volume does not have it.
fn read_log(dir: &Path, name: &str, rotated: bool) -> Result<Option<RockwheelLog>, String> {
    let path = dir.join(name);

    let meta = match std::fs::metadata(&path) {
        Ok(meta) if meta.is_file() => meta,
        Ok(_) => return Err(format!("'{}' is not a file", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("Cannot access '{}': {}", path.display(), e)),
    };

    let bytes = std::fs::read(&path).map_err(|e| format!("Cannot read '{}': {}", path.display(), e))?;
    let file_bytes = meta.len().max(bytes.len() as u64);

    let truncated = bytes.len() as u64 > MAX_LOG_BYTES;
    let mut slice = &bytes[..];
    if truncated {
        let capped = &bytes[..MAX_LOG_BYTES as usize];
        // Stop on a line boundary so the last line is not cut in half.
        slice = match capped.iter().rposition(|&b| b == b'\n') {
            Some(i) => &capped[..i + 1],
            None => capped,
        };
    }

    let text = String::from_utf8_lossy(slice).into_owned();
    let lines = text.lines().count();

    Ok(Some(RockwheelLog {
        name: name.to_string(),
        bytes: file_bytes,
        lines,
        truncated,
        rotated,
        text,
    }))
}

/// RockWheel's version, preferring the explicit `version:` field of a crash
/// record, then the `--- ... , Ns after start, <version>` header that
/// `health.log` and `accessory.log` start each entry with.
fn find_version(logs: &[RockwheelLog]) -> Option<String> {
    for name in ["crash.log", "health.log", "accessory.log"] {
        if let Some(log) = logs.iter().find(|log| log.name == name) {
            if let Some(version) = parse_version(&log.text) {
                return Some(version);
            }
        }
    }
    None
}

/// Pull RockWheel's version out of a log's text.
fn parse_version(text: &str) -> Option<String> {
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("version:") {
            let rest = rest.trim();
            if !rest.is_empty() {
                return Some(rest.to_string());
            }
        }

        // "--- 2026-12-21 15:15:11, 12 s after start, 3.0.0"
        if let Some(rest) = line.strip_prefix("--- ") {
            if rest.contains("after start") {
                if let Some((_, version)) = rest.rsplit_once(", ") {
                    let version = version.trim();
                    if !version.is_empty() {
                        return Some(version.to_string());
                    }
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// A throwaway volume under the system temp folder, removed on drop.
    struct TempVolume(PathBuf);

    impl TempVolume {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("podbox-rockwheel-{}", uuid::Uuid::new_v4()));
            fs::create_dir_all(&path).expect("create temp volume");
            TempVolume(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }

        /// Create `.rockbox` and write `text` into `name`, returning its path.
        fn write_log(&self, name: &str, text: &str) -> PathBuf {
            let dir = rockbox_dir(&self.0);
            fs::create_dir_all(&dir).expect("create .rockbox");
            let path = dir.join(name);
            fs::write(&path, text).expect("write log");
            path
        }
    }

    impl Drop for TempVolume {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn log_files_match_what_rockwheels_send_logs_collects() {
        assert_eq!(LOG_FILES, &["health.log", "crash.log", "accessory.log", "drive.txt"]);
        assert_eq!(MAX_LOG_BYTES, 1024 * 1024);
    }

    #[test]
    fn detects_a_rockwheel_volume() {
        let volume = TempVolume::new();
        assert!(!is_rockwheel(volume.path()), "an empty volume is Apple's firmware");

        fs::create_dir_all(rockbox_dir(volume.path())).expect("create .rockbox");
        assert!(is_rockwheel(volume.path()));
    }

    #[test]
    fn a_file_named_rockbox_is_not_a_rockwheel_volume() {
        let volume = TempVolume::new();
        fs::write(volume.path().join(ROCKBOX_DIR), "not a folder").expect("write file");

        assert!(!is_rockwheel(volume.path()));
        assert!(inspect(volume.path()).is_err());
    }

    #[test]
    fn inspecting_an_apple_firmware_volume_is_an_error() {
        let volume = TempVolume::new();
        let err = inspect(volume.path()).unwrap_err();

        assert!(err.contains("not running RockWheel"), "unexpected error: {err}");
        assert!(err.contains(ROCKBOX_DIR));
    }

    #[test]
    fn a_fresh_rockwheel_volume_reports_every_log_as_missing() {
        let volume = TempVolume::new();
        fs::create_dir_all(rockbox_dir(volume.path())).expect("create .rockbox");

        let install = inspect(volume.path()).expect("inspect");

        assert!(install.logs.is_empty(), "logs are written on USB connect and power-off");
        assert_eq!(install.missing, LOG_FILES.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(install.version, None);
        assert_eq!(install.rockbox_dir, rockbox_dir(volume.path()));
        assert_eq!(install.volume_root, volume.path());
    }

    #[test]
    fn reads_the_logs_rockwheel_writes() {
        let volume = TempVolume::new();
        let health = "--- 2026-12-21 15:15:11, 12 s after start, 3.0.0\nunreadable: <song 1>\n";
        let crash = "== crash record\nversion: 3.0.0\nwhen: 2026-12-21 15:15:11\nwhat: hang\n";
        let accessory = "--- 2026-12-21 15:15:11, 12 s after start, 3.0.0\nrefused: 0x04\n";
        let drive = "TOSHIBA MK3006GAL\n";

        volume.write_log("health.log", health);
        volume.write_log("crash.log", crash);
        volume.write_log("accessory.log", accessory);
        volume.write_log("drive.txt", drive);

        let install = inspect(volume.path()).expect("inspect");

        assert!(install.missing.is_empty(), "every log is present: {:?}", install.missing);
        assert_eq!(install.logs.len(), 4);

        let names: Vec<&str> = install.logs.iter().map(|log| log.name.as_str()).collect();
        assert_eq!(names, LOG_FILES.to_vec(), "logs come back in Send Logs' order");

        let log = &install.logs[0];
        assert_eq!(log.name, "health.log");
        assert_eq!(log.text, health);
        assert_eq!(log.lines, 2);
        assert_eq!(log.bytes, health.len() as u64);
        assert!(!log.truncated);
        assert!(!log.rotated);

        assert_eq!(install.logs[3].text, drive);
        assert_eq!(install.version.as_deref(), Some("3.0.0"));
    }

    #[test]
    fn reads_the_version_from_a_crash_record() {
        let volume = TempVolume::new();
        volume.write_log("crash.log", "== crash record\nversion: 3.0.0\nwhat: hang\n");

        let install = inspect(volume.path()).expect("inspect");
        assert_eq!(install.version.as_deref(), Some("3.0.0"));
    }

    #[test]
    fn reads_the_version_from_a_health_log_header_when_there_is_no_crash() {
        let volume = TempVolume::new();
        volume.write_log(
            "health.log",
            "--- 2026-12-21 15:15:11, 12 s after start, 3.0.0\nunreadable: <song 1>\n--- 42 s after start, 3.0.0\n",
        );

        let install = inspect(volume.path()).expect("inspect");
        assert_eq!(install.version.as_deref(), Some("3.0.0"));
    }

    #[test]
    fn a_log_without_a_version_leaves_it_none() {
        let volume = TempVolume::new();
        volume.write_log("health.log", "unreadable: <song 1>\n");

        let install = inspect(volume.path()).expect("inspect");
        assert_eq!(install.version, None);
    }

    #[test]
    fn finds_the_rotated_copies_rockwheel_keeps() {
        let volume = TempVolume::new();
        volume.write_log("health.log", "--- 42 s after start, 3.0.0\n");
        volume.write_log("crash.old.log", "== crash record\nversion: 2.1.0\n");

        let install = inspect(volume.path()).expect("inspect");

        let rotated: Vec<&RockwheelLog> = install.logs.iter().filter(|log| log.rotated).collect();
        assert_eq!(rotated.len(), 1);
        assert_eq!(rotated[0].name, "crash.old.log");
        assert_eq!(rotated[0].text, "== crash record\nversion: 2.1.0\n");

        // A rotated copy does not stand in for the file it replaced.
        assert!(install.missing.iter().any(|name| name == "crash.log"));
        // The version still comes from the current log, not the old copy.
        assert_eq!(install.version.as_deref(), Some("3.0.0"));
    }

    #[test]
    fn caps_a_huge_log_at_one_megabyte_on_a_line_boundary() {
        let volume = TempVolume::new();
        let line = "unreadable: <song 1>\n";
        let mut text = String::new();
        while text.len() <= MAX_LOG_BYTES as usize + line.len() {
            text.push_str(line);
        }
        volume.write_log("health.log", &text);

        let install = inspect(volume.path()).expect("inspect");
        let log = &install.logs[0];

        assert!(log.truncated);
        assert_eq!(log.bytes, text.len() as u64, "bytes keeps the size on disk");
        assert!(log.text.len() <= MAX_LOG_BYTES as usize);
        assert!(log.text.ends_with('\n'), "the cut lands on a line boundary");
        assert_eq!(log.lines, log.text.lines().count());
        assert!(log.lines > 0);
    }

    #[test]
    fn missing_logs_are_reported_individually() {
        let volume = TempVolume::new();
        volume.write_log("health.log", "--- 42 s after start, 3.0.0\n");

        let install = inspect(volume.path()).expect("inspect");

        assert_eq!(install.logs.len(), 1);
        assert_eq!(install.missing, vec!["crash.log", "accessory.log", "drive.txt"]);
    }
}
