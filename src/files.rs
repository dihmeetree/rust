//! Upload store backed by a directory on disk.

use std::fs;
use std::path::{Path, PathBuf};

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

fn upload_path(name: &str) -> PathBuf {
    Path::new(DATA_DIR).join(name)
}

/// Read a file the user previously stored in the upload directory.
pub fn read_upload(name: &str) -> std::io::Result<String> {
    fs::read_to_string(upload_path(name))
}

/// Persist `contents` under `name` in the upload directory.
pub fn save_upload(name: &str, contents: &str) -> std::io::Result<()> {
    fs::write(upload_path(name), contents)
}
