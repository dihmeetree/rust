//! Upload store backed by a directory on disk.

use std::fs;
use std::path::{Component, Path, PathBuf};

/// Directory that backs the upload store (created on first run).
pub const DATA_DIR: &str = "./data";

/// Make sure the upload directory exists and has a sample file in it.
pub fn ensure_data_dir() {
    let _ = fs::create_dir_all(DATA_DIR);
    let sample = Path::new(DATA_DIR).join("note.txt");
    if !sample.exists() {
        let _ = fs::write(sample, "hello from the uploads dir\n");
    }
}

/// Resolve `name` to a path directly inside the upload directory.
///
/// Only a single plain file name is accepted. Names with a directory part,
/// a root, or a `.`/`..` component are rejected with `InvalidInput`.
fn upload_path(name: &str) -> std::io::Result<PathBuf> {
    let mut parts = Path::new(name).components();
    match (parts.next(), parts.next()) {
        (Some(Component::Normal(_)), None) => Ok(Path::new(DATA_DIR).join(name)),
        _ => Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "file name must be a single plain name",
        )),
    }
}

/// Read a file the user previously stored in the upload directory.
pub fn read_upload(name: &str) -> std::io::Result<String> {
    fs::read_to_string(upload_path(name)?)
}

/// Persist `contents` under `name` in the upload directory.
pub fn save_upload(name: &str, contents: &str) -> std::io::Result<()> {
    fs::write(upload_path(name)?, contents)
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
}
