//! Writing the generated files, and finding those that are out of date or in the way.

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use laravel::ErrorContext as _;

use crate::typescript::HEADER;

/// What [`write`] changed.
#[derive(Debug, Default)]
pub(crate) struct Written {
    pub(crate) changed: Vec<PathBuf>,
    pub(crate) removed: Vec<PathBuf>,
}

/// A path where a generated file would go that the command doesn't replace.
#[derive(Debug)]
pub(crate) struct InTheWay {
    pub(crate) path: PathBuf,
    pub(crate) reason: &'static str,
}

/// The paths in `dir` that keep the command from writing: a file of your own where a generated
/// file or its temporary file goes, or a symbolic link on the way to one, which could lead the
/// writing elsewhere.
pub(crate) fn in_the_way(dir: &Path, files: &BTreeMap<PathBuf, String>) -> laravel::Result<Vec<InTheWay>> {
    let mut found = BTreeMap::new();
    for path in files.keys() {
        if let Some((path, reason)) = in_the_way_of(dir, path)? {
            found.entry(path).or_insert(reason);
        }
    }
    Ok(found
        .into_iter()
        .map(|(path, reason)| InTheWay { path, reason })
        .collect())
}

/// The first path that keeps the command from writing `path` in `dir`, and why.
fn in_the_way_of(dir: &Path, path: &Path) -> laravel::Result<Option<(PathBuf, &'static str)>> {
    let target = dir.join(path);
    let mut on_the_way = dir.to_path_buf();
    for component in path.components() {
        on_the_way.push(component);
        let Some(metadata) = metadata(&on_the_way)? else { break };
        if let Some(reason) = obstacle(&on_the_way, &metadata, on_the_way == target) {
            return Ok(Some((on_the_way, reason)));
        }
    }
    let temporary = temporary(&target);
    Ok(metadata(&temporary)?.map(|metadata| {
        let reason = if metadata.is_symlink() {
            SYMBOLIC_LINK
        } else {
            "where the command puts a file while writing it: left from an interrupted run, or yours"
        };
        (temporary, reason)
    }))
}

const SYMBOLIC_LINK: &str = "a symbolic link, which the command doesn't write through";

/// Why the command can't write at or through `path`, if it can't.
fn obstacle(path: &Path, metadata: &fs::Metadata, is_target: bool) -> Option<&'static str> {
    if metadata.is_symlink() {
        Some(SYMBOLIC_LINK)
    } else if is_target && metadata.is_dir() {
        Some("a directory where the command writes a file")
    } else if is_target {
        (!starts_with_header(path)).then_some("doesn't start with the line that says the command wrote it")
    } else {
        (!metadata.is_dir()).then_some("a file where the command needs a directory")
    }
}

/// Write the files that changed into `dir`, and remove generated files that are no longer
/// generated. Call it only when [`in_the_way`] found nothing: files of your own are never
/// replaced or removed.
pub(crate) fn write(dir: &Path, files: &BTreeMap<PathBuf, String>) -> laravel::Result<Written> {
    let mut written = Written::default();

    for (path, contents) in files {
        let path = dir.join(path);
        if write_file(&path, contents).with_context(|| format!("can't write {}", path.display()))? {
            written.changed.push(path);
        }
    }

    let actions = dir.join("actions");
    for path in stale(dir, files)? {
        fs::remove_file(&path).with_context(|| format!("can't remove {}", path.display()))?;
        remove_emptied_directories(&path, &actions).with_context(|| format!("can't tidy {}", actions.display()))?;
        written.removed.push(path);
    }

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

fn metadata(path: &Path) -> laravel::Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("can't read {}", path.display())),
    }
}

fn starts_with_header(path: &Path) -> bool {
    fs::read_to_string(path).is_ok_and(|contents| contents.starts_with(HEADER))
}

fn is_current(path: &Path, contents: &str) -> bool {
    fs::read_to_string(path).is_ok_and(|current| current == contents)
}

/// Where [`write_file`] puts the contents of `path` before they replace it.
fn temporary(path: &Path) -> PathBuf {
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".wayfinder-tmp");
    temporary.into()
}

/// Replace a file in one step, so Vite and `tsc` never see it half written, unless it's already
/// current. Returns whether it changed. The temporary file must not exist yet, so neither a
/// file nor a symbolic link there is written to.
fn write_file(path: &Path, contents: &str) -> io::Result<bool> {
    if is_current(path, contents) {
        return Ok(false);
    }
    let parent = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let temporary = temporary(path);
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?
        .write_all(contents.as_bytes())?;
    fs::rename(&temporary, path)?;
    Ok(true)
}

/// Generated files under `actions/` that are no longer generated: plain `.ts` files that start
/// with the header. Symbolic links are never followed.
fn stale(dir: &Path, files: &BTreeMap<PathBuf, String>) -> laravel::Result<Vec<PathBuf>> {
    let actions = dir.join("actions");
    let candidates = files_in(&actions).with_context(|| format!("can't read {}", actions.display()))?;
    Ok(candidates
        .into_iter()
        .filter(|path| {
            path.extension().is_some_and(|extension| extension == "ts")
                && !files.contains_key(path.strip_prefix(dir).unwrap_or(path))
                && starts_with_header(path)
        })
        .collect())
}

/// The plain files below `dir`, through its directories but not through symbolic links.
fn files_in(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry?;
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            files.extend(files_in(&entry.path())?);
        } else if file_type.is_file() {
            files.push(entry.path());
        }
    }
    files.sort();
    Ok(files)
}

/// Remove the directories that removing `file` left empty, up to `root`; empty directories of
/// your own stay.
fn remove_emptied_directories(file: &Path, root: &Path) -> io::Result<()> {
    for directory in file.ancestors().skip(1).take_while(|directory| *directory != root) {
        if fs::read_dir(directory)?.next().is_some() {
            break;
        }
        fs::remove_dir(directory)?;
    }
    Ok(())
}
