//! Turns the PAM profile on and off through Debian's own `pam-auth-update`.

use anyhow::{bail, Context, Result};
use std::fs;
use std::process::{Command, Stdio};

const COMMON: &str = "/etc/pam.d/common-auth";

pub fn enabled() -> bool {
    fs::read_to_string(COMMON)
        .is_ok_and(|t| t.lines().any(|l| !l.trim_start().starts_with('#') && l.contains("pam_sapa.so")))
}

pub fn set(on: bool) -> Result<()> {
    let out = Command::new("/usr/sbin/pam-auth-update")
        .args([if on { "--enable" } else { "--disable" }, "sapa", "sapa-password"])
        .env("DEBIAN_FRONTEND", "noninteractive")
        .env("PATH", "/usr/sbin:/usr/bin:/sbin:/bin")
        .stdin(Stdio::null())
        .output()
        .context("run pam-auth-update")?;
    if enabled() != on {
        bail!(
            "The login settings did not change. If {COMMON} was edited by hand, run: sudo pam-auth-update --force\n{}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(())
}

/// Other face login tools that would compete for the camera.
pub fn rivals() -> Vec<String> {
    let mut found: Vec<String> = fs::read_dir("/etc/pam.d")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| fs::read_to_string(e.path()).ok())
        .flat_map(|t| {
            ["howdy", "irlume", "biopass"]
                .into_iter()
                .filter(|n| t.lines().any(|l| !l.trim_start().starts_with('#') && l.contains(n)))
                .map(String::from)
                .collect::<Vec<_>>()
        })
        .collect();
    found.sort();
    found.dedup();
    found
}
