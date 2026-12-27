use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportReport {
    pub files: usize,
    pub directories: usize,
    pub bytes: u64,
    pub destinations: Vec<PathBuf>,
    pub skipped: Vec<String>,
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "dropped-item".into())
}

fn unique_destination(root: &Path, name: &str) -> PathBuf {
    let candidate = root.join(name);
    if !candidate.exists() {
        return candidate;
    }
    let path = Path::new(name);
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| name.into());
    let extension = path
        .extension()
        .map(|extension| format!(".{}", extension.to_string_lossy()));
    for index in 1..1000 {
        let candidate = root.join(format!(
            "{stem} ({index}){}",
            extension.as_deref().unwrap_or("")
        ));
        if !candidate.exists() {
            return candidate;
        }
    }
    root.join(format!("{stem}-{}", std::process::id()))
}

fn copy_item(source: &Path, destination: &Path, report: &mut ImportReport) -> Result<(), String> {
    let metadata = fs::symlink_metadata(source)
        .map_err(|error| format!("read {}: {error}", source.display()))?;
    if metadata.file_type().is_symlink() {
        report
            .skipped
            .push(format!("{} (symlink)", source.display()));
        return Ok(());
    }
    if metadata.is_dir() {
        report.directories += 1;
        fs::create_dir_all(destination)
            .map_err(|error| format!("create {}: {error}", destination.display()))?;
        let entries = fs::read_dir(source)
            .map_err(|error| format!("read folder {}: {error}", source.display()))?;
        for entry in entries {
            let entry = entry.map_err(|error| format!("read folder entry: {error}"))?;
            copy_item(&entry.path(), &destination.join(entry.file_name()), report)?;
        }
        return Ok(());
    }
    if !metadata.is_file() {
        report
            .skipped
            .push(format!("{} (unsupported file type)", source.display()));
        return Ok(());
    }
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("create {}: {error}", parent.display()))?;
    }
    fs::copy(source, destination).map_err(|error| {
        format!(
            "copy {} to {}: {error}",
            source.display(),
            destination.display()
        )
    })?;
    report.files += 1;
    report.bytes = report.bytes.saturating_add(metadata.len());
    Ok(())
}

/// Copy dropped files/folders into the shared root, recursively and with
/// collision-safe names. Items already inside the share, the share itself, and
/// ancestors of the share are skipped so a drop can never recursively copy the
/// destination into itself.
pub fn import_paths(root: &Path, paths: &[PathBuf]) -> Result<ImportReport, String> {
    fs::create_dir_all(root).map_err(|error| format!("create {}: {error}", root.display()))?;
    let canonical_root = root
        .canonicalize()
        .map_err(|error| format!("resolve {}: {error}", root.display()))?;
    let mut report = ImportReport::default();
    for source in paths {
        let canonical_source = source
            .canonicalize()
            .map_err(|error| format!("resolve {}: {error}", source.display()))?;
        if canonical_source.starts_with(&canonical_root) {
            report
                .skipped
                .push(format!("{} (already shared)", source.display()));
            continue;
        }
        if canonical_root.starts_with(&canonical_source) {
            report
                .skipped
                .push(format!("{} (contains the shared folder)", source.display()));
            continue;
        }
        let destination = unique_destination(&canonical_root, &file_name(&canonical_source));
        copy_item(&canonical_source, &destination, &mut report)?;
        report.destinations.push(destination);
    }
    Ok(report)
}

pub fn summarize(report: &ImportReport) -> String {
    let mut parts = Vec::new();
    if report.files > 0 {
        parts.push(format!(
            "{} file{}",
            report.files,
            if report.files == 1 { "" } else { "s" }
        ));
    }
    if report.directories > 0 {
        parts.push(format!(
            "{} folder{}",
            report.directories,
            if report.directories == 1 { "" } else { "s" }
        ));
    }
    if parts.is_empty() {
        "Nothing new to share".into()
    } else {
        format!("Shared {}", parts.join(" and "))
    }
}
