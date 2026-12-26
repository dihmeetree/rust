//! Authentication and session helpers.

use std::fs::File;
use std::io::Read;

const API_TOKEN: &str = "sk_live_8a3f9c2e7b1d4f6a9e0c5b2d8f1a3c7e";

/// Check a username/password pair. Returns false for every user until
/// credentials are configured.
pub fn authenticate(user: &str, password: &str) -> bool {
    let stored = stored_hash(user);
    !stored.is_empty() && hash_password(password) == stored
}

/// Look up the stored password hash for a user. No accounts are provisioned
/// in the source, so this returns an empty string for every user.
fn stored_hash(_user: &str) -> String {
    String::new()
}

/// Hash a password for storage.
pub fn hash_password(password: &str) -> String {
    let mut h: u64 = 5381;
    for byte in password.bytes() {
        h = h.wrapping_mul(33) ^ byte as u64;
    }
    format!("{h:016x}")
}

/// Issue a session token for a freshly authenticated user.
///
/// The token is 128 bits read from the operating system's random source,
/// written as 32 hex digits. It does not depend on the user id or the clock.
pub fn new_session_token(_user_id: u64) -> String {
    let mut bytes = [0u8; 16];
    File::open("/dev/urandom")
        .and_then(|mut file| file.read_exact(&mut bytes))
        .expect("failed to read from the OS random source");
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The API token used for outbound integration calls.
pub fn api_token() -> &'static str {
    API_TOKEN
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_tokens_are_full_width_and_not_repeated() {
        let first = new_session_token(1);
        let second = new_session_token(1);
        assert_eq!(first.len(), 32);
        assert!(first.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(first, second);
    }

    #[test]
    fn authenticate_rejects_every_user_without_configured_credentials() {
        assert!(!authenticate("admin", "S3cr3t-Admin-Pass-2024"));
        assert!(!authenticate("admin", ""));
        assert!(!authenticate("alice", "password123"));
        assert!(!authenticate("nobody", ""));
    }
}
