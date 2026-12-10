//! Writing the generated files, and finding those that are out of date or in the way.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use icu_normalizer::ComposingNormalizerBorrowed;
use laravel::ErrorContext as _;

use crate::page_modules;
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
/// file goes, or a symbolic link on the way to one, which could lead the writing elsewhere.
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
        if let Some(reason) = obstacle(&on_the_way, &metadata, on_the_way == target)? {
            return Ok(Some((on_the_way, reason)));
        }
    }
    Ok(None)
}

/// Why the command can't write at or through `path`, if it can't.
fn obstacle(path: &Path, metadata: &fs::Metadata, is_target: bool) -> laravel::Result<Option<&'static str>> {
    Ok(if metadata.is_symlink() {
        Some("a symbolic link, which the command doesn't write through")
    } else if is_target && metadata.is_dir() {
        Some("a directory where the command writes a file")
    } else if is_target {
        (!starts_with_header(path)?).then_some("doesn't start with the line that says the command wrote it")
    } else {
        (!metadata.is_dir()).then_some("a file where the command needs a directory")
    })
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
        if path.starts_with(&actions) {
            remove_emptied_directories(&path, &actions).with_context(|| format!("can't tidy {}", actions.display()))?;
        }
        written.removed.push(path);
    }

    Ok(written)
}

/// The files in `dir` that [`write`] would change or remove.
pub(crate) fn outdated(dir: &Path, files: &BTreeMap<PathBuf, String>) -> laravel::Result<Vec<PathBuf>> {
    let mut outdated = Vec::new();
    for (path, contents) in files {
        let path = dir.join(path);
        if !is_current(&path, contents)? {
            outdated.push(path);
        }
    }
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

fn starts_with_header(path: &Path) -> laravel::Result<bool> {
    Ok(text(path)?.is_some_and(|contents| contents.starts_with(HEADER)))
}

fn is_current(path: &Path, contents: &str) -> laravel::Result<bool> {
    Ok(text(path)?.is_some_and(|current| current == contents))
}

/// The text of `path`, or `None` when there is no file or it isn't text, as no generated file is.
fn text(path: &Path) -> laravel::Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::InvalidData) => Ok(None),
        Err(error) => Err(error).with_context(|| format!("can't read {}", path.display())),
    }
}

/// The start of a temporary file's name, which [`leftovers`] looks for.
const TEMPORARY_PREFIX: &str = ".wayfinder-";

/// Replace a file in one step, so Vite and `tsc` never see it half written, unless it's already
/// current. Returns whether it changed.
fn write_file(path: &Path, contents: &str) -> laravel::Result<bool> {
    if is_current(path, contents)? {
        return Ok(false);
    }
    replace(path, contents)?;
    Ok(true)
}

/// Write `contents` to a new file with a random name next to `path`, then rename it to `path`. If
/// either fails, `Drop` removes the new file again.
fn replace(path: &Path, contents: &str) -> io::Result<()> {
    let parent = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let mut builder = tempfile::Builder::new();
    builder.prefix(TEMPORARY_PREFIX);
    // As any new file, as `umask` leaves it, rather than the temporary file's owner-only mode.
    #[cfg(unix)]
    builder.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o666));
    let mut temporary = builder.tempfile_in(parent)?;
    temporary.write_all(contents.as_bytes())?;
    temporary.persist(path)?;
    Ok(())
}

/// Generated files under `actions/` that are no longer generated: plain `.ts` files that start
/// with the header. Symbolic links are never followed.
fn stale(dir: &Path, files: &BTreeMap<PathBuf, String>) -> laravel::Result<Vec<PathBuf>> {
    let actions = dir.join("actions");
    let mut candidates = files_in(&actions).with_context(|| format!("can't read {}", actions.display()))?;
    // Written only on request: a run without it takes the file of an earlier one away.
    let page_modules = dir.join(page_modules::FILE);
    if page_modules.is_file() {
        candidates.push(page_modules);
    }
    let mut stale = Vec::new();
    for path in candidates {
        let is_generated = files.contains_key(&composed(path.strip_prefix(dir).unwrap_or(&path)));
        let is_typescript = path.extension().is_some_and(|extension| extension == "ts");
        if is_typescript && !is_generated && starts_with_header(&path)? {
            stale.push(path);
        }
    }
    Ok(stale)
}

/// Temporary files a run left behind when it was killed while writing, as no `Drop` ran then:
/// `.wayfinder-…` next to the generated files. They stay for you to delete, as the command only
/// removes files with its header, and a temporary file may not have it yet.
pub(crate) fn leftovers(dir: &Path) -> laravel::Result<Vec<PathBuf>> {
    let mut leftovers = Vec::new();
    for generated in [dir.join("actions"), dir.join("wayfinder")] {
        let files = files_in(&generated).with_context(|| format!("can't read {}", generated.display()))?;
        leftovers.extend(files.into_iter().filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(TEMPORARY_PREFIX))
        }));
    }
    Ok(leftovers)
}

/// `path` in Unicode's composed form, NFC, as the generated paths are: a file system may list
/// `grüße.ts` decomposed, as `gru\u{308}ße.ts`, as macOS's HFS+ does.
fn composed(path: &Path) -> PathBuf {
    path.to_str().map_or_else(
        || path.to_path_buf(),
        |path| PathBuf::from(ComposingNormalizerBorrowed::new_nfc().normalize(path).into_owned()),
    )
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_write_leaves_no_file_behind() {
        let dir = tempfile::tempdir().unwrap();
        let in_the_way = dir.path().join("users.ts");
        fs::create_dir(&in_the_way).unwrap();
        fs::write(in_the_way.join("mine.ts"), "mine").unwrap();

        replace(&in_the_way, "generated").unwrap_err();

        let left: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(left, ["users.ts"]);
        assert_eq!(fs::read_to_string(in_the_way.join("mine.ts")).unwrap(), "mine");
    }
}
