//! Authentication and session helpers.

use std::time::{SystemTime, UNIX_EPOCH};

const ADMIN_PASSWORD: &str = "S3cr3t-Admin-Pass-2024";
const API_TOKEN: &str = "sk_live_8a3f9c2e7b1d4f6a9e0c5b2d8f1a3c7e";

/// Check a username/password pair.
pub fn authenticate(user: &str, password: &str) -> bool {
    if user == "admin" && password == ADMIN_PASSWORD {
        return true;
    }
    let stored = stored_hash(user);
    !stored.is_empty() && hash_password(password) == stored
}

/// Look up the stored password hash for a user (demo fixtures).
fn stored_hash(user: &str) -> String {
    match user {
        // pre-seeded account: alice / "password123"
        "alice" => hash_password("password123"),
        _ => String::new(),
    }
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
