//! Keeps the login password sealed so a face login can open the keyring.
//!
//! GNOME Keyring and KWallet are encrypted with the login password. When a face
//! replaces typing it, something has to supply it. The password is encrypted by
//! `systemd-creds` with a key held in the TPM plus a key on this disk, and only
//! the root daemon can ask for it back.

use crate::store::{private_dir, write_atomic, VAULT};
use anyhow::{bail, ensure, Context, Result};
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

/// Name and number both count: a new account that gets a deleted one's number starts empty.
fn path(uid: u32, user: &str) -> Result<PathBuf> {
    ensure!(!user.is_empty() && !user.contains(['/', '\0']) && !user.starts_with('.'), "unusable user name");
    Ok(Path::new(VAULT).join(format!("{uid}-{user}.cred")))
}

/// The label sealed into the credential, so files cannot be swapped between accounts.
fn label(uid: u32, user: &str) -> String {
    let user: String = user.bytes().map(|b| format!("{b:02x}")).collect();
    format!("--name=sapa-{uid}-{user}")
}

pub fn exists(uid: u32, user: &str) -> bool {
    path(uid, user).is_ok_and(|p| p.exists())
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

pub fn seal(uid: u32, user: &str, password: &Secret) -> Result<()> {
    private_dir(VAULT)?;
    let name = label(uid, user);
    // No PCR binding: firmware and Secure Boot key updates would lock the vault
    // and bring the keyring prompt back.
    let args: &[&str] = if has_tpm() {
        &["encrypt", "--with-key=host+tpm2", "--tpm2-pcrs=", &name, "-", "-"]
    } else {
        &["encrypt", "--with-key=host", &name, "-", "-"]
    };
    let blob = creds(args, password.bytes())?;
    write_atomic(&path(uid, user)?, &blob, 0o600)
}

pub fn open(uid: u32, user: &str) -> Result<Option<Secret>> {
    let blob = match std::fs::read(path(uid, user)?) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    creds(&["decrypt", &label(uid, user), "-", "-"], &blob).map(|p| Some(Secret::new(p)))
}

pub fn delete(uid: u32, user: &str) -> Result<()> {
    // Version 0.1 used this name.
    remove(&Path::new(VAULT).join(format!("{uid}.cred")))?;
    remove(&path(uid, user)?)
}

fn remove(p: &Path) -> Result<()> {
    match std::fs::remove_file(p) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}

/// Reseals a password stored by version 0.1, which knew the account by number only.
pub fn migrate(uid: u32, user: &str) -> Result<()> {
    let old = Path::new(VAULT).join(format!("{uid}.cred"));
    if !old.exists() {
        return Ok(());
    }
    let blob = std::fs::read(&old)?;
    let password = Secret::new(creds(&["decrypt", &format!("--name=sapa-{uid}"), "-", "-"], &blob)?);
    seal(uid, user, &password)?;
    remove(&old)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accounts_cannot_share_or_escape_a_file() {
        assert_ne!(path(1000, "budi").unwrap(), path(1000, "ani").unwrap());
        assert_ne!(label(1000, "budi"), label(1000, "ani"));
        for bad in ["", "../budi", "a/b", ".x"] {
            assert!(path(1000, bad).is_err(), "{bad}");
        }
    }
}
