//! Writing the generated files, and finding those that are out of date.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use laravel::ErrorContext as _;

use crate::typescript::HEADER;

/// What [`write`] changed.
#[derive(Debug, Default)]
pub(crate) struct Written {
    pub(crate) changed: Vec<PathBuf>,
    pub(crate) removed: Vec<PathBuf>,
}

/// Write the files that changed into `dir`, and remove generated files that are no longer
/// generated, without ever touching a file of your own.
pub(crate) fn write(dir: &Path, files: &BTreeMap<PathBuf, String>) -> laravel::Result<Written> {
    let mut written = Written::default();

    for (path, contents) in files {
        let path = dir.join(path);
        if write_file(&path, contents).with_context(|| format!("can't write {}", path.display()))? {
            written.changed.push(path);
        }
    }

    for path in stale(dir, files)? {
        fs::remove_file(&path).with_context(|| format!("can't remove {}", path.display()))?;
        written.removed.push(path);
    }
    let actions = dir.join("actions");
    remove_empty_directories(&actions).with_context(|| format!("can't tidy {}", actions.display()))?;

    Ok(written)
}

/// The files in `dir` that [`write`] would change or remove.
pub(crate) fn outdated(dir: &Path, files: &BTreeMap<PathBuf, String>) -> laravel::Result<Vec<PathBuf>> {
    let mut outdated: Vec<PathBuf> = files
        .iter()
        .map(|(path, contents)| (dir.join(path), contents))
        .filter(|(path, contents)| !is_current(path, contents))
        .map(|(path, _)| path)
        .collect();
    outdated.extend(stale(dir, files)?);
    Ok(outdated)
}

fn is_current(path: &Path, contents: &str) -> bool {
    fs::read_to_string(path).is_ok_and(|current| current == contents)
}

/// Replace a file in one step, so Vite and `tsc` never see it half written, unless it's already
/// current. Returns whether it changed.
fn write_file(path: &Path, contents: &str) -> io::Result<bool> {
    if is_current(path, contents) {
        return Ok(false);
    }
    let parent = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".wayfinder-tmp");
    fs::write(&temporary, contents)?;
    fs::rename(&temporary, path)?;
    Ok(true)
}

/// Generated files under `actions/` that are no longer generated.
fn stale(dir: &Path, files: &BTreeMap<PathBuf, String>) -> laravel::Result<Vec<PathBuf>> {
    let actions = dir.join("actions");
    let candidates = files_in(&actions).with_context(|| format!("can't read {}", actions.display()))?;
    Ok(candidates
        .into_iter()
        .filter(|path| {
            path.extension().is_some_and(|extension| extension == "ts")
                && !files.contains_key(path.strip_prefix(dir).unwrap_or(path))
                && fs::read_to_string(path).is_ok_and(|contents| contents.starts_with(HEADER))
        })
        .collect())
}

fn files_in(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            files.extend(files_in(&entry.path())?);
        } else {
            files.push(entry.path());
        }
    }
    files.sort();
    Ok(files)
}

/// Remove directories left empty by removing stale files, from the deepest up.
fn remove_empty_directories(dir: &Path) -> io::Result<()> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    for entry in entries {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            remove_empty_directories(&entry.path())?;
        }
    }
    if fs::read_dir(dir)?.next().is_none() {
        fs::remove_dir(dir)?;
    }
    Ok(())
}
