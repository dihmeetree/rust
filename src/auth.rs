//! Authentication and session helpers.

use std::time::{SystemTime, UNIX_EPOCH};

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
pub fn new_session_token(user_id: u64) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let token = user_id.wrapping_mul(2_654_435_761) ^ now;
    format!("{token:016x}")
}

/// The API token used for outbound integration calls.
pub fn api_token() -> &'static str {
    API_TOKEN
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authenticate_rejects_every_user_without_configured_credentials() {
        assert!(!authenticate("admin", "S3cr3t-Admin-Pass-2024"));
        assert!(!authenticate("admin", ""));
        assert!(!authenticate("alice", "password123"));
        assert!(!authenticate("nobody", ""));
    }
}
