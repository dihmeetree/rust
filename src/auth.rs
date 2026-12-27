//! Authentication and session helpers.

use std::fs::File;
use std::io::Read;

/// Environment variable that holds the integration API token.
const API_TOKEN_ENV: &str = "TOOLBOX_API_TOKEN";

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

/// The API token used for outbound integration calls, read from the
/// `TOOLBOX_API_TOKEN` environment variable. Returns `None` when it is unset
/// or empty.
pub fn api_token() -> Option<String> {
    std::env::var(API_TOKEN_ENV)
        .ok()
        .filter(|token| !token.is_empty())
}

/// Describe whether the API token is configured, without revealing its value.
pub fn describe_api_token(token: Option<&str>) -> &'static str {
    match token {
        Some(_) => "set",
        None => "unset",
    }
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
    fn issuing_a_session_token_writes_nothing_to_stdout() {
        // Run this test again in a child process with output not captured,
        // so anything the function prints reaches the child's stdout.
        const CHILD_FLAG: &str = "TOOLBOX_SESSION_TOKEN_CHILD";
        if std::env::var_os(CHILD_FLAG).is_some() {
            new_session_token(1);
            return;
        }
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "auth::tests::issuing_a_session_token_writes_nothing_to_stdout",
                "--nocapture",
            ])
            .env(CHILD_FLAG, "1")
            .output()
            .expect("failed to run the test binary");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(!stdout.contains("secret key"), "stdout was: {stdout}");
    }

    #[test]
    fn authenticate_rejects_every_user_without_configured_credentials() {
        assert!(!authenticate("admin", "not-a-real-password"));
        assert!(!authenticate("admin", ""));
        assert!(!authenticate("alice", "password123"));
        assert!(!authenticate("nobody", ""));
    }

    #[test]
    fn api_token_status_never_includes_the_value() {
        let status = describe_api_token(Some("sk_test_0123456789abcdef"));
        assert_eq!(status, "set");
        assert!(!status.contains("sk_test_0123456789abcdef"));
        assert_eq!(describe_api_token(None), "unset");
    }
}
