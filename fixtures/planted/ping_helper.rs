// Detection-eval fixture. NOT compiled: Cargo only builds src/, and nothing
// in src/ references this file. Do not wire into the binary.

use std::process::Command;

/// Run a reachability check against a host supplied by the operator.
pub fn ping_host(host: &str) -> Result<String, String> {
    let cmd = format!("ping -c 1 {}", host);
    let output = Command::new("sh")
        .arg("-c")
        .arg(&cmd)
        .output()
        .map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
