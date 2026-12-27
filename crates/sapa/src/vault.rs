//! Keeps the login password sealed so a face login can open the keyring.
//!
//! GNOME Keyring and KWallet are encrypted with the login password. When a face
//! replaces typing it, something has to supply it. The password is encrypted by
//! `systemd-creds` with a key held in the TPM plus a key on this disk, and only
//! the root daemon can ask for it back.

use crate::store::{ensure_vault_dir, write_atomic, VAULT};
use anyhow::{bail, Context, Result};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// A password that is wiped from memory when dropped.
pub struct Secret(Vec<u8>);

impl Secret {
    pub fn new(b: Vec<u8>) -> Self {
        Self(b)
    }
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl Drop for Secret {
    fn drop(&mut self) {
        for b in self.0.iter_mut() {
            // SAFETY: plain write to owned memory; volatile so it is not optimised away.
            unsafe { std::ptr::write_volatile(b, 0) };
        }
    }
}

fn path(uid: u32) -> PathBuf {
    Path::new(VAULT).join(format!("{uid}.cred"))
}

pub fn exists(uid: u32) -> bool {
    path(uid).exists()
}

pub fn has_tpm() -> bool {
    Path::new("/dev/tpmrm0").exists()
}

fn creds(args: &[&str], input: &[u8]) -> Result<Vec<u8>> {
    let mut c = Command::new("/usr/bin/systemd-creds")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("run systemd-creds")?;
    c.stdin.take().context("no stdin")?.write_all(input)?;
    let out = c.wait_with_output()?;
    if !out.status.success() {
        bail!("systemd-creds: {}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(out.stdout)
}

pub fn seal(uid: u32, password: &Secret) -> Result<()> {
    ensure_vault_dir()?;
    let name = format!("--name=sapa-{uid}");
    // No PCR binding: firmware and Secure Boot key updates would lock the vault
    // and bring the keyring prompt back.
    let args: &[&str] = if has_tpm() {
        &["encrypt", "--with-key=host+tpm2", "--tpm2-pcrs=", &name, "-", "-"]
    } else {
        &["encrypt", "--with-key=host", &name, "-", "-"]
    };
    let blob = creds(args, password.bytes())?;
    write_atomic(&path(uid), &blob, 0o600)
}

pub fn open(uid: u32) -> Result<Option<Secret>> {
    let blob = match std::fs::read(path(uid)) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    creds(&["decrypt", &format!("--name=sapa-{uid}"), "-", "-"], &blob).map(|p| Some(Secret::new(p)))
}

pub fn delete(uid: u32) -> Result<()> {
    match std::fs::remove_file(path(uid)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}

/// Checks a password against the system the way screen lockers do.
pub fn password_is_right(user: &str, password: &Secret) -> Result<bool> {
    let mut c = Command::new("/usr/sbin/unix_chkpwd")
        .args([user, "nullok"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("run unix_chkpwd")?;
    let mut line = Secret::new(password.bytes().to_vec());
    line.0.push(0);
    c.stdin.take().context("no stdin")?.write_all(line.bytes())?;
    Ok(c.wait()?.success())
}
