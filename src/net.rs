//! Network diagnostics helpers.

use std::process::Command;

/// Ping `host` once and return the command's stdout.
///
/// Operators use this from the `ping` subcommand to check reachability from the
/// machine running the toolbox. The host must be a hostname or IP address made
/// of ASCII letters, digits, `.`, `-` and `:`; anything else is rejected with
/// `InvalidInput` before `ping` is started.
pub fn ping_host(host: &str) -> std::io::Result<String> {
    validate_host(host)?;
    let output = Command::new("ping").args(["-c", "1", "--", host]).output()?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn validate_host(host: &str) -> std::io::Result<()> {
    let allowed = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':');
    if host.is_empty() || host.starts_with('-') || !host.chars().all(allowed) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("invalid host: {host:?}"),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_shell_syntax_without_running_it() {
        let marker = std::env::temp_dir().join(format!("ping-marker-{}", std::process::id()));
        let _ = std::fs::remove_file(&marker);
        let host = format!("127.0.0.1; touch {}", marker.display());

        let err = ping_host(&host).expect_err("host with shell syntax must be rejected");

        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
        assert!(!marker.exists(), "shell syntax in host was executed");
    }

    #[test]
    fn rejects_empty_and_option_like_hosts() {
        assert!(validate_host("").is_err());
        assert!(validate_host("-f").is_err());
        assert!(validate_host("a b").is_err());
        assert!(validate_host("$(id)").is_err());
    }

    #[test]
    fn accepts_hostnames_and_addresses() {
        assert!(validate_host("example.com").is_ok());
        assert!(validate_host("my-host.internal").is_ok());
        assert!(validate_host("127.0.0.1").is_ok());
        assert!(validate_host("::1").is_ok());
    }
}
