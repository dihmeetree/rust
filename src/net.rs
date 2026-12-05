//! Network diagnostics helpers.

use std::process::Command;

/// Ping `host` once and return the command's stdout.
///
/// Operators use this from the `ping` subcommand to check reachability from the
/// machine running the toolbox.
pub fn ping_host(host: &str) -> std::io::Result<String> {
    let command = format!("ping -c 1 {host}");
    let output = Command::new("sh").arg("-c").arg(&command).output()?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
