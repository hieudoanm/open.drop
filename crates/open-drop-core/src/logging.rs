use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value};

const DEFAULT_MAX_LOG_BYTES: u64 = 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LogLevel {
    Info,
    Warning,
    Error,
}

impl LogLevel {
    fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

#[derive(Debug)]
struct LogSink {
    path: PathBuf,
    max_bytes: u64,
}

/// Synchronous JSON-lines file logger shared by the CLI and desktop server.
///
/// The log intentionally has no access to pairing tokens. Callers pass only
/// operational metadata such as relative transfer paths, byte counts, statuses
/// and client addresses.
#[derive(Clone, Debug)]
pub struct TransferLogger {
    sink: Arc<Mutex<LogSink>>,
    path: PathBuf,
    component: Option<String>,
}

impl TransferLogger {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, String> {
        Self::open_with_limit(path, DEFAULT_MAX_LOG_BYTES)
    }

    fn open_with_limit(path: impl AsRef<Path>, max_bytes: u64) -> Result<Self, String> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("create log folder {}: {error}", parent.display()))?;
        }
        open_append(&path).map_err(|error| format!("open log file {}: {error}", path.display()))?;
        restrict_to_owner(&path)
            .map_err(|error| format!("secure log file {}: {error}", path.display()))?;
        Ok(Self {
            sink: Arc::new(Mutex::new(LogSink {
                path: path.clone(),
                max_bytes: max_bytes.max(128),
            })),
            path,
            component: None,
        })
    }

    pub fn with_component(mut self, component: impl Into<String>) -> Self {
        self.component = Some(component.into());
        self
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn info(&self, event: &str, fields: Value) {
        self.log(LogLevel::Info, event, fields);
    }

    pub fn warning(&self, event: &str, fields: Value) {
        self.log(LogLevel::Warning, event, fields);
    }

    pub fn error(&self, event: &str, fields: Value) {
        self.log(LogLevel::Error, event, fields);
    }

    fn log(&self, level: LogLevel, event: &str, fields: Value) {
        let mut object = Map::new();
        object.insert("ts".into(), Value::from(rfc3339_now()));
        object.insert("level".into(), Value::from(level.as_str()));
        object.insert("event".into(), Value::from(event));
        object.insert("pid".into(), Value::from(std::process::id()));
        if let Some(component) = &self.component {
            object.insert("component".into(), Value::from(component.as_str()));
        }
        if let Value::Object(fields) = fields {
            for (key, value) in fields {
                let reserved = matches!(key.as_str(), "ts" | "level" | "event")
                    || key.to_ascii_lowercase().contains("token");
                if !reserved {
                    object.insert(key, value);
                }
            }
        }
        let Ok(mut line) = serde_json::to_string(&Value::Object(object)) else {
            return;
        };
        line.push('\n');
        let sink = match self.sink.lock() {
            Ok(sink) => sink,
            Err(poisoned) => poisoned.into_inner(),
        };
        let _ = rotate_if_needed(&sink.path, sink.max_bytes);
        if let Ok(mut file) = open_append(&sink.path) {
            let _ = file.write_all(line.as_bytes());
        }
    }
}

#[cfg(target_os = "macos")]
fn platform_log_path() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("Library")
        .join("Logs")
        .join("OpenDrop")
        .join("open-drop.log")
}

#[cfg(target_os = "windows")]
fn platform_log_path() -> PathBuf {
    dirs::data_local_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(std::env::temp_dir)
        .join("OpenDrop")
        .join("logs")
        .join("open-drop.log")
}

#[cfg(all(unix, not(target_os = "macos")))]
fn platform_log_path() -> PathBuf {
    dirs::state_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(std::env::temp_dir)
        .join("open-drop")
        .join("logs")
        .join("open-drop.log")
}

#[cfg(not(any(unix, target_os = "windows")))]
fn platform_log_path() -> PathBuf {
    std::env::temp_dir()
        .join("open-drop")
        .join("logs")
        .join("open-drop.log")
}

/// Platform-local persistent log file. The location is user-owned and never
/// leaves the machine; `OPEN_DROP_LOG` can point the frontends elsewhere.
pub fn default_log_path() -> PathBuf {
    platform_log_path()
}

pub fn configured_log_path() -> PathBuf {
    std::env::var_os("OPEN_DROP_LOG")
        .map(PathBuf::from)
        .unwrap_or_else(default_log_path)
}

fn open_append(path: &Path) -> std::io::Result<File> {
    let mut options = OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}

#[cfg(unix)]
fn restrict_to_owner(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))
}

#[cfg(not(unix))]
fn restrict_to_owner(_path: &Path) -> std::io::Result<()> {
    Ok(())
}

fn rotated_path(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "open-drop.log".into());
    path.with_file_name(format!("{name}.1"))
}

fn rotate_if_needed(path: &Path, max_bytes: u64) -> std::io::Result<()> {
    let size = match fs::metadata(path) {
        Ok(metadata) => metadata.len(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    if size < max_bytes {
        return Ok(());
    }
    let backup = rotated_path(path);
    match fs::remove_file(&backup) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    fs::rename(path, backup)
}

fn rfc3339_now() -> String {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let seconds = duration.as_secs() as i64;
    let days = seconds.div_euclid(86_400);
    let time = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        time / 3600,
        (time % 3600) / 60,
        time % 60
    )
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    if month <= 2 {
        year += 1;
    }
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn civil_dates_match_unix_epoch_and_leap_year() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(18_262), (2020, 1, 1));
        assert_eq!(civil_from_days(18_321), (2020, 2, 29));
    }

    #[test]
    fn writes_json_lines_without_reserved_token_fields() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("open-drop.log");
        let logger = TransferLogger::open(&path).unwrap();
        logger.info(
            "test_event",
            json!({"path":"hello.txt","bytes":3,"pairing_token":"must-not-persist"}),
        );
        let content = fs::read_to_string(&path).unwrap();
        assert!(content.contains("\"event\":\"test_event\""));
        assert!(content.contains("\"path\":\"hello.txt\""));
        assert!(!content.contains("pairing_token"));
        assert!(!content.contains("must-not-persist"));
    }

    #[cfg(unix)]
    #[test]
    fn new_logs_are_owner_readable_only() {
        use std::os::unix::fs::PermissionsExt;
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("open-drop.log");
        let _logger = TransferLogger::open(&path).unwrap();
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }

    #[test]
    fn rotates_oversized_logs_to_one_backup() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("open-drop.log");
        fs::write(&path, "x".repeat(256)).unwrap();
        rotate_if_needed(&path, 128).unwrap();
        assert!(!path.exists());
        assert_eq!(
            fs::read_to_string(rotated_path(&path)).unwrap(),
            "x".repeat(256)
        );
    }
}
