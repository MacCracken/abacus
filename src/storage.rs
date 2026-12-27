//! Files under `~/.abacus`: bounded reads, private and atomic writes.

use std::ffi::OsString;
use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// Largest file that is read. A full history is 1000 entries of 4096 bytes, each of which
/// may be a control character and take six bytes in JSON.
const MAX_FILE_LEN: u64 = 32 * 1024 * 1024;

/// `~/.abacus`, or `None` without a usable `HOME`: nothing is persisted then,
/// rather than written to whatever the current directory is.
#[must_use]
pub fn data_dir() -> Option<PathBuf> {
    data_dir_in(std::env::var_os("HOME"))
}

fn data_dir_in(home: Option<OsString>) -> Option<PathBuf> {
    let home = PathBuf::from(home?);
    home.is_absolute().then(|| home.join(".abacus"))
}

/// The contents of `path`, or `None` if there is no such file.
pub fn read(path: &Path) -> io::Result<Option<String>> {
    // Looked at before opening: opening a FIFO would block.
    let metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    if !metadata.is_file() {
        return Err(io::Error::other("not a regular file"));
    }

    let mut text = String::new();
    let read = fs::File::open(path)?
        .take(MAX_FILE_LEN + 1)
        .read_to_string(&mut text)?;
    if read as u64 > MAX_FILE_LEN {
        return Err(io::Error::other("file is too large"));
    }
    Ok(Some(text))
}

/// Replace `path` by a file only the user can read. If abacus is killed or the disk is
/// full, the old contents stay in place.
pub fn write(path: &Path, contents: &str) -> io::Result<()> {
    let path = follow_links(path);
    let dir = path
        .parent()
        .ok_or_else(|| io::Error::other("path has no parent directory"))?;
    create_private_dir(dir)?;

    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}.tmp", std::process::id()));
    let temporary = dir.join(name);

    let result = write_private(&temporary, contents).and_then(|()| fs::rename(&temporary, &path));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

/// Where to write for `path`: a symlink is written through and not replaced, also one to
/// a file that does not exist yet.
fn follow_links(path: &Path) -> PathBuf {
    let mut path = path.to_path_buf();
    // As many as Linux follows
    for _ in 0..40 {
        match fs::read_link(&path) {
            Ok(target) => path = path.parent().unwrap_or(Path::new("")).join(target),
            Err(_) => break,
        }
    }
    path
}

fn create_private_dir(dir: &Path) -> io::Result<()> {
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(dir)
}

fn write_private(path: &Path, contents: &str) -> io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)?.write_all(contents.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_goes_below_an_absolute_home_or_nowhere() {
        for home in [None, Some(""), Some("home")] {
            assert_eq!(data_dir_in(home.map(OsString::from)), None, "{home:?}");
        }
        #[cfg(unix)]
        assert_eq!(
            data_dir_in(Some("/home/x".into())),
            Some(PathBuf::from("/home/x/.abacus"))
        );
    }

    #[test]
    fn missing_file_is_none() {
        let dir = tempfile::tempdir().unwrap();
        assert!(read(&dir.path().join("none")).unwrap().is_none());
    }

    #[test]
    fn directories_and_large_files_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        assert!(read(dir.path()).is_err());
        #[cfg(unix)]
        assert!(read(Path::new("/dev/null")).is_err());

        let large = dir.path().join("large");
        fs::File::create(&large)
            .unwrap()
            .set_len(MAX_FILE_LEN + 1)
            .unwrap();
        assert!(read(&large).is_err());
    }

    #[test]
    fn write_replaces_and_leaves_no_temporary_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub").join("file");
        write(&path, "one").unwrap();
        write(&path, "two").unwrap();
        assert_eq!(read(&path).unwrap().as_deref(), Some("two"));
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);

        // Nor after a failure: a directory cannot be replaced.
        let taken = dir.path().join("sub").join("taken");
        fs::create_dir(&taken).unwrap();
        assert!(write(&taken, "three").is_err());
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 2);
    }

    /// Whoever has the old file open still has the old contents.
    #[cfg(unix)]
    #[test]
    fn a_file_is_replaced_and_not_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("file");
        write(&path, "one").unwrap();
        let mut before = fs::File::open(&path).unwrap();
        write(&path, "two").unwrap();
        let mut text = String::new();
        before.read_to_string(&mut text).unwrap();
        assert_eq!(text, "one");
    }

    #[cfg(unix)]
    #[test]
    fn files_are_private_and_symlinks_survive() {
        use std::os::unix::fs::{PermissionsExt, symlink};

        let dir = tempfile::tempdir().unwrap();
        let (target, link) = (dir.path().join("target"), dir.path().join("link"));
        symlink("target", &link).unwrap();
        // First to a file that is not there, then over it
        write(&link, "one").unwrap();
        write(&link, "two").unwrap();

        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(read(&target).unwrap().as_deref(), Some("two"));
        let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&target), 0o600);
        write(&dir.path().join("new").join("file"), "").unwrap();
        assert_eq!(mode(&dir.path().join("new")), 0o700);
    }
}
