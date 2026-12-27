//! Turns face unlock on and off in the login settings, through the tool the system has for that:
//! `pam-auth-update` on Debian and Ubuntu, `authselect` on Fedora and Red Hat.

use anyhow::{bail, ensure, Context, Result};
use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

const DEBIAN_TOOL: &str = "/usr/sbin/pam-auth-update";
const DEBIAN_FILE: &str = "/etc/pam.d/common-auth";

const FEDORA_TOOL: &str = "/usr/bin/authselect";
const FEDORA_FILES: [&str; 2] = ["/etc/pam.d/system-auth", "/etc/pam.d/password-auth"];
/// Our copy of the profile that was active, with the face check added.
const PROFILE: &str = "custom/sapa";
const PROFILE_DIR: &str = "/etc/authselect/custom/sapa";
/// Remembers which profile that was.
const BASE: &str = "/etc/authselect/custom/sapa/sapa-base";

pub fn uses_authselect() -> bool {
    !Path::new(DEBIAN_TOOL).exists() && Path::new(FEDORA_TOOL).exists()
}

fn has_face_check(file: &str) -> bool {
    fs::read_to_string(file)
        .is_ok_and(|t| t.lines().any(|l| l.trim_start().starts_with("auth") && l.contains("pam_sapa.so")))
}

pub fn enabled() -> bool {
    if uses_authselect() {
        FEDORA_FILES.iter().all(|f| has_face_check(f))
    } else {
        has_face_check(DEBIAN_FILE)
    }
}

pub fn set(on: bool) -> Result<()> {
    match (uses_authselect(), on) {
        (true, true) => authselect_on(),
        (true, false) => authselect_off(),
        (false, _) => pam_auth_update(on),
    }
}

fn run(tool: &str, args: &[&str]) -> Result<Output> {
    Command::new(tool)
        .args(args)
        .env("DEBIAN_FRONTEND", "noninteractive")
        .env("LC_ALL", "C")
        .env("PATH", "/usr/sbin:/usr/bin:/sbin:/bin")
        .stdin(Stdio::null())
        .output()
        .with_context(|| format!("run {tool}"))
}

fn pam_auth_update(on: bool) -> Result<()> {
    let out = run(DEBIAN_TOOL, &[if on { "--enable" } else { "--disable" }, "sapa", "sapa-password"])?;
    if enabled() != on {
        bail!(
            "The login settings did not change. If {DEBIAN_FILE} was edited by hand, run: sudo pam-auth-update --force\n{}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(())
}

fn authselect(args: &[&str]) -> Result<String> {
    let out = run(FEDORA_TOOL, args)?;
    let text = |b: &[u8]| String::from_utf8_lossy(b).trim().to_string();
    if !out.status.success() {
        bail!("authselect {}: {} {}", args.join(" "), text(&out.stderr), text(&out.stdout));
    }
    Ok(text(&out.stdout))
}

/// The active profile and its features.
fn selected() -> Result<(String, Vec<String>)> {
    let line = authselect(&["current", "--raw"]).unwrap_or_default();
    let mut words = line.split_whitespace().map(String::from);
    let profile = words.next().context(
        "The login settings of this computer are not managed by authselect, so Sapa leaves them alone. \
         To let authselect manage them, run: sudo authselect select local --force",
    )?;
    Ok((profile, words.collect()))
}

fn select(profile: &str, features: &[String]) -> Result<()> {
    let mut args = vec!["select", profile];
    args.extend(features.iter().map(String::as_str));
    authselect(&args).map(|_| ())
}

fn authselect_on() -> Result<()> {
    let (profile, features) = selected()?;
    if profile == PROFILE {
        refresh()?;
        ensure!(enabled(), NOT_ALLOWED);
        return Ok(());
    }
    ensure!(
        authselect(&["check"]).is_ok() && unedited(&profile, &features)?,
        "The login settings were edited by hand, so Sapa leaves them alone. \
         This brings back the managed version: sudo authselect apply-changes"
    );
    let _ = fs::remove_dir_all(PROFILE_DIR);
    let done = (|| -> Result<()> {
        // Links keep everything we do not change in step with the original profile.
        let links = ["--symlink-meta", "--symlink-nsswitch", "--symlink-pam", "--symlink-dconf"];
        authselect(&[&["create-profile", "sapa", "--base-on", &profile], &links[..]].concat())?;
        crate::store::write_atomic(Path::new(BASE), profile.as_bytes(), 0o644)?;
        write_profile()?;
        select(PROFILE, &features)?;
        ensure!(enabled(), NOT_ALLOWED);
        Ok(())
    })();
    if done.is_err() {
        if selected().is_ok_and(|(p, _)| p == PROFILE) {
            select(&profile, &features)?;
        }
        let _ = fs::remove_dir_all(PROFILE_DIR);
    }
    done
}

/// Whether the files still say what authselect would write. Its own check does not look at that.
fn unedited(profile: &str, features: &[String]) -> Result<bool> {
    let rules = |t: &str| -> Vec<String> {
        let words = |l: &str| l.split_whitespace().collect::<Vec<_>>().join(" ");
        t.lines().map(words).filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with("File ")).collect()
    };
    for (name, option) in [("system-auth", "-s"), ("password-auth", "-p"), ("postlogin", "-o")] {
        let mut args = vec!["test", profile];
        args.extend(features.iter().map(String::as_str));
        args.push(option);
        if rules(&authselect(&args)?) != rules(&fs::read_to_string(Path::new("/etc/pam.d").join(name))?) {
            return Ok(false);
        }
    }
    Ok(true)
}

const NOT_ALLOWED: &str = "This computer requires a smart card or a security key at every login. \
    A face must not replace that, so face unlock stays off.";

fn authselect_off() -> Result<()> {
    if let Ok((profile, features)) = selected() {
        if profile == PROFILE {
            let base = fs::read_to_string(BASE).context("read which login profile was used before")?;
            select(base.trim(), &features)?;
        }
    }
    ensure!(!enabled(), "The login settings still use Sapa. Choose another profile with: sudo authselect select local");
    match fs::remove_dir_all(PROFILE_DIR) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}

/// Brings our copy up to date after an update of authselect or Sapa.
pub fn refresh() -> Result<()> {
    if uses_authselect() && selected().is_ok_and(|(p, _)| p == PROFILE) && write_profile()? {
        authselect(&["apply-changes"])?;
    }
    Ok(())
}

/// Writes the three changed files. Returns whether anything is different now.
fn write_profile() -> Result<bool> {
    let base = fs::read_to_string(BASE)?;
    let base = base.trim();
    let dir = match base.strip_prefix("custom/") {
        Some(name) => Path::new("/etc/authselect/custom").join(name),
        None => {
            let vendor = Path::new("/usr/share/authselect/vendor").join(base);
            if vendor.exists() {
                vendor
            } else {
                Path::new("/usr/share/authselect/default").join(base)
            }
        }
    };
    let mut changed = false;
    for name in ["system-auth", "password-auth", "postlogin"] {
        let from = dir.join(name);
        let original = fs::read_to_string(&from).with_context(|| format!("read {}", from.display()))?;
        let new = add_face_check(name, &original).with_context(|| format!("{} looks unfamiliar", from.display()))?;
        let to = Path::new(PROFILE_DIR).join(name);
        if to.is_symlink() || fs::read_to_string(&to).ok().as_deref() != Some(&new) {
            crate::store::write_atomic(&to, new.as_bytes(), 0o644)?;
            changed = true;
        }
    }
    Ok(changed)
}

/// Adds our lines to one template of an authselect profile.
fn add_face_check(name: &str, template: &str) -> Option<String> {
    // Where a second factor is required, a face alone must not be enough.
    let line = |kind: &str, control: &str, args: &str| {
        format!("{kind:<11} {control:<44} pam_sapa.so{args} {{exclude if \"with-smartcard-required\" or \"with-pam-u2f-2fa\"}}\n")
    };
    if name == "postlogin" {
        // This file is run after a wrong password too, so the module waits for the account stage.
        return Some(line("auth", "optional", " password-typed") + template);
    }
    // The face comes before the fingerprint, whose reader would wait for a finger first. It stays
    // behind the leading checks that everyone has to pass, such as the lock after wrong passwords.
    let mut wanted = [
        (line("auth", "[success=done default=ignore]", ""), "auth", false),
        (line("account", "optional", ""), "account", false),
        (line("password", "optional", ""), "password", false),
    ];
    let mut out = String::new();
    for l in template.split_inclusive('\n') {
        let mut words = l.split_whitespace();
        let kind = words.next().unwrap_or("").trim_start_matches('-');
        let control = words.next().unwrap_or("");
        for (ours, of, done) in &mut wanted {
            let here = match *of {
                "auth" => !matches!(control, "required" | "requisite"),
                "password" => l.contains("pam_unix.so"),
                _ => true,
            };
            if !*done && kind == *of && here {
                out += ours;
                *done = true;
            }
        }
        out += l;
    }
    wanted.iter().all(|w| w.2).then_some(out)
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

#[cfg(test)]
mod tests {
    use super::*;

    /// From authselect 1.8, shortened.
    const SSSD: &str = r#"auth required pam_env.so
auth required pam_faillock.so preauth silent {include if "with-faillock"}
auth sufficient pam_fprintd.so {include if "with-fingerprint"}
auth [default=1 ignore=ignore success=ok] pam_localuser.so
auth sufficient pam_unix.so
auth required pam_deny.so

account required pam_access.so {include if "with-pamaccess"}
account required pam_unix.so

password requisite pam_pwquality.so local_users_only
password [default=1 ignore=ignore success=ok] pam_localuser.so {include if "with-pwhistory"}
password requisite pam_pwhistory.so use_authtok {include if "with-pwhistory"}
password sufficient pam_unix.so yescrypt shadow use_authtok
password required pam_deny.so

session required pam_unix.so
"#;

    #[test]
    fn the_face_comes_after_required_checks_and_before_the_finger() {
        let t = add_face_check("system-auth", SSSD).unwrap();
        let at = |needle: &str| t.lines().position(|l| l.contains(needle)).unwrap();
        let ours: Vec<usize> = t.lines().enumerate().filter(|(_, l)| l.contains("pam_sapa")).map(|(i, _)| i).collect();
        assert_eq!(ours.len(), 3);
        assert_eq!((ours[0], ours[0] + 1), (at("preauth") + 1, at("pam_fprintd")));
        assert_eq!(ours[1] + 1, at("pam_access"));
        // A rule before it may skip one line, and that has to stay the history check.
        assert_eq!((ours[2] - 1, ours[2] + 1), (at("pam_pwhistory"), at("yescrypt")));
        // Nothing of the original is lost or changed.
        let rest: String = t.split_inclusive('\n').filter(|l| !l.contains("pam_sapa")).collect();
        assert_eq!(rest, SSSD);
    }

    #[test]
    fn a_required_second_factor_switches_the_face_off() {
        for (name, text) in [("system-auth", SSSD), ("postlogin", "")] {
            let t = add_face_check(name, text).unwrap();
            for l in t.lines().filter(|l| l.contains("pam_sapa")) {
                assert!(l.ends_with(r#"{exclude if "with-smartcard-required" or "with-pam-u2f-2fa"}"#), "{l}");
            }
        }
    }

    #[test]
    fn an_unfamiliar_file_is_left_alone() {
        assert_eq!(add_face_check("system-auth", "auth required pam_deny.so\n"), None);
    }
}
