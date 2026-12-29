//! Turns face unlock on and off in the login settings, through the tool the system has for that:
//! `pam-auth-update` on Debian and Ubuntu, `authselect` on Fedora and Red Hat. Arch has no such
//! tool, so there three lines go into the one file every login reads, and come out again.

use anyhow::{bail, ensure, Context, Result};
use std::ffi::CStr;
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

const ARCH_FILE: &str = "/etc/pam.d/system-auth";

#[derive(Clone, Copy, PartialEq)]
enum Way {
    Debian,
    Fedora,
    Arch,
}

fn way() -> Way {
    if Path::new(DEBIAN_TOOL).exists() {
        Way::Debian
    } else if Path::new(FEDORA_TOOL).exists() {
        Way::Fedora
    } else {
        Way::Arch
    }
}

/// The groups whose members polkit treats as administrators here.
pub fn admin_groups() -> &'static [&'static CStr] {
    match way() {
        Way::Debian => &[c"sudo", c"admin"],
        Way::Fedora | Way::Arch => &[c"wheel"],
    }
}

fn has_face_check(file: &str) -> bool {
    fs::read_to_string(file).is_ok_and(|t| {
        t.lines().any(|l| l.trim_start().trim_start_matches('-').starts_with("auth") && l.contains("pam_sapa.so"))
    })
}

pub fn enabled() -> bool {
    match way() {
        Way::Debian => has_face_check(DEBIAN_FILE),
        Way::Fedora => FEDORA_FILES.iter().all(|f| has_face_check(f)),
        Way::Arch => has_face_check(ARCH_FILE),
    }
}

pub fn set(on: bool) -> Result<()> {
    match (way(), on) {
        (Way::Debian, _) => pam_auth_update(on),
        (Way::Fedora, true) => authselect_on(),
        (Way::Fedora, false) => authselect_off(),
        (Way::Arch, _) => edit_directly(on),
    }?;
    let_agents_ask()
}

const SUDOERS: &str = "/etc/sudoers.d/sapa";

/// AI agents run `sudo -n`, which fails without asking anyone unless this setting is there.
///
/// It lets nobody in. sudo only goes through the login modules before it gives up, and Sapa's asks
/// in a window. The next one wants a password and gets none.
pub fn let_agents_ask() -> Result<()> {
    let c = crate::store::config();
    let path = Path::new(SUDOERS);
    if enabled() && c.admin && c.programs && path.parent().is_some_and(Path::is_dir) {
        let text = "# Written by Sapa: lets \"sudo -n\", as AI agents use it, ask for a face check.\n\
            # Turn it off in the Sapa app under \"AI agents and scripts\".\n\
            Defaults noninteractive_auth\n";
        return crate::store::write_atomic(path, text.as_bytes(), 0o440);
    }
    match fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e).context(SUDOERS),
        _ => Ok(()),
    }
}

fn edit_directly(on: bool) -> Result<()> {
    let path = Path::new(ARCH_FILE);
    if !path.exists() && !on {
        return Ok(());
    }
    let now = fs::read_to_string(path).with_context(|| format!("read {ARCH_FILE}"))?;
    let without: String = now.split_inclusive('\n').filter(|l| !l.contains("pam_sapa.so")).collect();
    let new = if on {
        ensure!(!path.is_symlink(), UNKNOWN);
        add_face_lines(&without).context(UNKNOWN)?
    } else {
        without
    };
    if new != now {
        crate::store::write_atomic(path, new.as_bytes(), 0o644)?;
    }
    ensure!(enabled() == on, "The login settings did not change");
    Ok(())
}

const UNKNOWN: &str = "/etc/pam.d/system-auth is not the one Arch Linux ships, or it requires a second step such as a \
    security key. Sapa leaves it alone, because a face could otherwise skip that step.";

/// Adds our lines to Arch's system-auth.
///
/// Other files include this one and go on after it, for example to open the keyring. So a face must
/// not end the login there. It jumps to where a correct password would arrive.
fn add_face_lines(original: &str) -> Option<String> {
    let lines: Vec<&str> = original.split_inclusive('\n').collect();
    let kind = |l: &str| l.split_whitespace().next().unwrap_or("").trim_start_matches('-').to_string();
    let control = |l: &str| l.split_whitespace().nth(1).unwrap_or("").to_string();
    let required = |l: &str| matches!(control(l).as_str(), "required" | "requisite");
    let auth: Vec<usize> = (0..lines.len()).filter(|&i| kind(lines[i]) == "auth").collect();
    // Checks everyone has to pass come first and stay first.
    let start = auth.iter().position(|&i| !required(lines[i]))?;
    let goal = start + auth[start..].iter().position(|&i| lines[i].contains("pam_permit.so"))?;
    let skipped: Vec<&str> = auth[start..goal].iter().map(|&i| lines[i]).collect();
    let known = |l: &&str| {
        ["pam_systemd_home.so", "pam_unix.so", "pam_faillock.so", "pam_fprintd.so"].iter().any(|m| l.contains(m))
    };
    if !skipped.iter().all(|l| known(l) && !required(l) && !matches!(control(l).as_str(), "include" | "substack"))
        || !skipped.iter().any(|l| l.contains("pam_unix.so"))
        || !skipped.last()?.contains("default=die")
    {
        return None;
    }
    let after_password = (0..lines.len()).rfind(|&i| kind(lines[i]) == "password")?;
    let mut out = String::new();
    for (i, l) in lines.iter().enumerate() {
        if i == auth[start] {
            out += &format!("-auth      {:<28}pam_sapa.so\n", format!("[success={} default=ignore]", skipped.len()));
        }
        out += l;
        if i == auth[goal] {
            // Reached only with a correct password or an accepted face.
            out += &format!("-auth      {:<28}pam_sapa.so          password-accepted\n", "optional");
        }
        if i == after_password {
            out += &format!("-password  {:<28}pam_sapa.so\n", "optional");
        }
    }
    Some(out)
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
    match way() {
        Way::Fedora if selected().is_ok_and(|(p, _)| p == PROFILE) && write_profile()? => {
            authselect(&["apply-changes"]).map(|_| ())
        }
        Way::Arch if enabled() => edit_directly(true),
        _ => Ok(()),
    }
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

    /// As shipped by pambase 20260616, shortened.
    const ARCH: &str = "#%PAM-1.0

auth       required                    pam_faillock.so      preauth
# Optionally use requisite above.
-auth      [success=2 default=ignore]  pam_systemd_home.so
auth       [success=1 default=bad]     pam_unix.so          try_first_pass nullok
auth       [default=die]               pam_faillock.so      authfail
auth       optional                    pam_permit.so
auth       required                    pam_env.so
auth       required                    pam_faillock.so      authsucc

account    required                    pam_unix.so

-password  [success=1 default=ignore]  pam_systemd_home.so
password   required                    pam_unix.so          try_first_pass nullok shadow
password   optional                    pam_permit.so

session    required                    pam_unix.so
";

    #[test]
    fn on_arch_a_face_arrives_where_a_password_would() {
        let t = add_face_lines(ARCH).unwrap();
        let auth: Vec<&str> = t.lines().filter(|l| l.trim_start_matches('-').starts_with("auth")).collect();
        assert!(auth[0].contains("preauth"));
        assert!(auth[1].contains("[success=3 default=ignore]") && auth[1].contains("pam_sapa.so"));
        assert!(auth[1 + 1 + 3].contains("pam_permit.so"), "{t}");
        // Behind the line that ends a wrong password.
        assert!(auth[4].contains("default=die") && auth[6].contains("password-accepted"));
        let rest: String = t.split_inclusive('\n').filter(|l| !l.contains("pam_sapa")).collect();
        assert_eq!(rest, ARCH);
        // With a fingerprint reader added, the jump covers it too.
        let finger = ARCH.replace("-auth ", "auth sufficient pam_fprintd.so\n-auth ");
        assert!(add_face_lines(&finger).unwrap().contains("[success=4 default=ignore]"));
    }

    #[test]
    fn on_arch_a_face_never_skips_a_second_step() {
        for step in
            ["auth required pam_u2f.so cue\n", "auth include other\n", "auth [success=ok default=die] pam_oath.so\n"]
        {
            assert_eq!(
                add_face_lines(&ARCH.replace("auth       optional ", &format!("{step}auth       optional "))),
                None
            );
        }
        assert_eq!(add_face_lines("auth include system-login\n"), None);
        assert_eq!(add_face_lines(""), None);
    }

    #[test]
    fn an_unfamiliar_file_is_left_alone() {
        assert_eq!(add_face_check("system-auth", "auth required pam_deny.so\n"), None);
    }
}
