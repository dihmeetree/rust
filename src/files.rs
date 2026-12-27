//! Upload store backed by a directory on disk.

use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

/// Directory that backs the upload store (created on first run).
pub const DATA_DIR: &str = "./data";

/// Make sure the upload directory exists and has a sample file in it.
pub fn ensure_data_dir() {
    ensure_data_dir_in(Path::new(DATA_DIR));
}

fn ensure_data_dir_in(dir: &Path) {
    if let Ok(meta) = fs::symlink_metadata(dir) {
        if meta.file_type().is_symlink() {
            return;
        }
    }
    let _ = fs::create_dir_all(dir);
    let sample = dir.join("note.txt");
    let _ = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(sample)
        .and_then(|mut file| file.write_all(b"hello from the uploads dir\n"));
}

/// Resolve `name` to a path directly inside the upload directory.
///
/// Only a single plain file name is accepted. Names with a directory part,
/// a root, or a `.`/`..` component are rejected with `InvalidInput`.
fn upload_path(name: &str) -> std::io::Result<PathBuf> {
    upload_path_in(Path::new(DATA_DIR), name)
}

/// Resolve `name` inside `dir`, as `upload_path` does for the upload directory.
///
/// An entry that already exists must be a regular file or directory itself,
/// not a symbolic link or another special file, so reads and writes only
/// touch the entry in `dir`. `dir` itself must not be a symbolic link.
fn upload_path_in(dir: &Path, name: &str) -> std::io::Result<PathBuf> {
    let mut parts = Path::new(name).components();
    match (parts.next(), parts.next()) {
        (Some(Component::Normal(_)), None) => {}
        _ => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "file name must be a single plain name",
            ))
        }
    }
    if let Ok(meta) = fs::symlink_metadata(dir) {
        if meta.file_type().is_symlink() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "upload directory is a symbolic link",
            ));
        }
    }
    let path = dir.join(name);
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_file() || meta.is_dir() => Ok(path),
        Ok(_) => Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "upload entry is not a regular file",
        )),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(path),
        Err(e) => Err(e),
    }
}

/// Largest upload, in bytes, that `read_upload` will return.
pub const MAX_READ_BYTES: u64 = 1024 * 1024;

/// Read a file the user previously stored in the upload directory.
pub fn read_upload(name: &str) -> std::io::Result<String> {
    read_upload_in(Path::new(DATA_DIR), name)
}

/// Read `name` from `dir`, returning at most `MAX_READ_BYTES` of text.
///
/// Reads at most one byte past the limit, so a larger entry is rejected
/// with `InvalidData` without loading all of it.
fn read_upload_in(dir: &Path, name: &str) -> std::io::Result<String> {
    let path = upload_path_in(dir, name)?;
    let file = open_single_link(&path, OpenOptions::new().read(true))?;
    let mut contents = String::new();
    file.take(MAX_READ_BYTES + 1)
        .read_to_string(&mut contents)?;
    if contents.len() as u64 > MAX_READ_BYTES {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "upload is larger than the read limit",
        ));
    }
    Ok(contents)
}

/// Persist `contents` under `name` in the upload directory.
pub fn save_upload(name: &str, contents: &str) -> std::io::Result<()> {
    save_upload_in(Path::new(DATA_DIR), name, contents)
}

/// Write `contents` to `name` in `dir`, creating or replacing the entry.
fn save_upload_in(dir: &Path, name: &str, contents: &str) -> std::io::Result<()> {
    let path = upload_path_in(dir, name)?;
    // Open without truncating so the link count can be checked before any
    // existing contents are discarded.
    let mut file = open_single_link(&path, OpenOptions::new().write(true).create(true))?;
    file.set_len(0)?;
    file.write_all(contents.as_bytes())
}

/// Open `path` with `options`. On Unix a symbolic link at `path` is not
/// followed: the open fails instead of reaching the link's target.
fn open_no_follow(path: &Path, options: &OpenOptions) -> std::io::Result<fs::File> {
    let mut options = options.clone();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW);
    }
    options.open(path)
}

/// Open `path` with `options` as `open_no_follow` does, then refuse a regular
/// file that has more than one hard link. The link count is read from the
/// opened file, so the check applies to the same file that is used.
fn open_single_link(path: &Path, options: &OpenOptions) -> std::io::Result<fs::File> {
    let file = open_no_follow(path, options)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if file.metadata()?.nlink() > 1 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "upload entry has more than one hard link",
            ));
        }
    }
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_file_name_stays_in_data_dir() {
        let path = upload_path("note.txt").unwrap();
        assert_eq!(path, Path::new(DATA_DIR).join("note.txt"));
    }

    #[test]
    fn names_that_leave_data_dir_are_rejected() {
        let names = [
            "../escape.txt",
            "../../../../etc/hostname",
            "/etc/hostname",
            "a/b.txt",
            "..",
            ".",
            "",
        ];
        for name in names {
            assert!(upload_path(name).is_err(), "accepted {name:?}");
            assert!(read_upload(name).is_err(), "read accepted {name:?}");
        }
    }

    #[test]
    fn upload_at_read_limit_is_returned_and_larger_one_is_rejected() {
        let dir =
            std::env::temp_dir().join(format!("toolbox-upload-test-{}-limit", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let limit = MAX_READ_BYTES as usize;
        fs::write(dir.join("at.txt"), "a".repeat(limit)).unwrap();
        fs::write(dir.join("over.txt"), "a".repeat(limit + 1)).unwrap();

        let at = read_upload_in(&dir, "at.txt");
        let over = read_upload_in(&dir, "over.txt");
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(at.unwrap().len(), limit);
        assert_eq!(over.unwrap_err().kind(), std::io::ErrorKind::InvalidData);
    }

    #[cfg(unix)]
    #[test]
    fn sample_is_not_written_through_a_symlinked_data_dir() {
        let base =
            std::env::temp_dir().join(format!("toolbox-data-test-{}-linked", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let target = base.join("target");
        fs::create_dir_all(&target).unwrap();
        let link = base.join("data");
        std::os::unix::fs::symlink(&target, &link).unwrap();

        ensure_data_dir_in(&link);
        let created = target.join("note.txt").exists();
        let _ = fs::remove_dir_all(&base);

        assert!(!created, "wrote the sample through a symbolic link");
    }

    #[cfg(unix)]
    #[test]
    fn existing_symlink_in_data_dir_is_rejected() {
        let dir = std::env::temp_dir().join(format!(
            "toolbox-upload-test-{}-symlink",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let target = dir.join("target.txt");
        fs::write(&target, "original").unwrap();
        let link = dir.join("link.txt");
        std::os::unix::fs::symlink(&target, &link).unwrap();

        let result = upload_path_in(&dir, "link.txt");
        let _ = fs::remove_dir_all(&dir);

        assert!(result.is_err(), "accepted a symbolic link");
    }

    #[cfg(unix)]
    #[test]
    fn named_pipe_in_data_dir_is_rejected() {
        let dir =
            std::env::temp_dir().join(format!("toolbox-upload-test-{}-fifo", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let status = std::process::Command::new("mkfifo")
            .arg(dir.join("pipe"))
            .status()
            .unwrap();
        assert!(status.success(), "mkfifo failed");

        let result = upload_path_in(&dir, "pipe");
        let _ = fs::remove_dir_all(&dir);

        assert!(result.is_err(), "accepted a named pipe");
    }

    #[cfg(unix)]
    #[test]
    fn open_does_not_follow_a_symlink_at_the_entry() {
        let dir = std::env::temp_dir().join(format!(
            "toolbox-upload-test-{}-nofollow",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let target = dir.join("target.txt");
        fs::write(&target, "original").unwrap();
        let link = dir.join("link.txt");
        std::os::unix::fs::symlink(&target, &link).unwrap();

        let read = open_no_follow(&link, OpenOptions::new().read(true));
        let write = open_no_follow(&link, OpenOptions::new().write(true).truncate(true));
        let kept = fs::read_to_string(&target).unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert!(read.is_err(), "read followed a symbolic link");
        assert!(write.is_err(), "write followed a symbolic link");
        assert_eq!(kept, "original");
    }

    #[cfg(unix)]
    #[test]
    fn upload_dir_that_is_a_symlink_is_not_used() {
        let base =
            std::env::temp_dir().join(format!("toolbox-upload-test-{}-dirlink", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let target = base.join("target");
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("kept.txt"), "original").unwrap();
        let link = base.join("data");
        std::os::unix::fs::symlink(&target, &link).unwrap();

        let saved = save_upload_in(&link, "planted.txt", "planted");
        let read = read_upload_in(&link, "kept.txt");
        let planted = target.join("planted.txt").exists();
        let kept = fs::read_to_string(target.join("kept.txt")).unwrap();
        let _ = fs::remove_dir_all(&base);

        assert!(saved.is_err(), "saved through a symbolic link directory");
        assert!(read.is_err(), "read through a symbolic link directory");
        assert!(!planted, "wrote into the link target");
        assert_eq!(kept, "original");
    }

    #[test]
    fn saved_upload_reads_back() {
        let dir =
            std::env::temp_dir().join(format!("toolbox-upload-test-{}-save", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let saved = save_upload_in(&dir, "note.txt", "first");
        let saved_again = save_upload_in(&dir, "note.txt", "second");
        let read = read_upload_in(&dir, "note.txt");
        let _ = fs::remove_dir_all(&dir);

        assert!(saved.is_ok() && saved_again.is_ok());
        assert_eq!(read.unwrap(), "second");
    }

    #[cfg(unix)]
    #[test]
    fn entry_with_more_than_one_link_is_not_read_or_written() {
        let base = std::env::temp_dir()
            .join(format!("toolbox-upload-test-{}-hardlink", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let dir = base.join("data");
        fs::create_dir_all(&dir).unwrap();
        let outside = base.join("outside.txt");
        fs::write(&outside, "original").unwrap();
        fs::hard_link(&outside, dir.join("hl.txt")).unwrap();

        let read = read_upload_in(&dir, "hl.txt");
        let saved = save_upload_in(&dir, "hl.txt", "clobbered");
        let kept = fs::read_to_string(&outside).unwrap();
        let _ = fs::remove_dir_all(&base);

        assert!(read.is_err(), "read a hard-linked entry");
        assert!(saved.is_err(), "saved over a hard-linked entry");
        assert_eq!(kept, "original");
    }
}
