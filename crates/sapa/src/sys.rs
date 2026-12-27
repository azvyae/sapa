//! Users, login sessions and the laptop lid.

use std::ffi::{CStr, CString};
use std::fs;

pub fn euid() -> u32 {
    // SAFETY: always succeeds.
    unsafe { libc::geteuid() }
}

fn passwd<F>(call: F) -> Option<(String, u32)>
where
    F: Fn(*mut libc::passwd, *mut libc::c_char, usize, *mut *mut libc::passwd) -> i32,
{
    let mut buf = vec![0 as libc::c_char; 16384];
    // SAFETY: zeroed passwd is a valid out-parameter; strings live in `buf`.
    unsafe {
        let mut pw: libc::passwd = std::mem::zeroed();
        let mut res = std::ptr::null_mut();
        if call(&mut pw, buf.as_mut_ptr(), buf.len(), &mut res) != 0 || res.is_null() {
            return None;
        }
        Some((CStr::from_ptr(pw.pw_name).to_str().ok()?.to_string(), pw.pw_uid))
    }
}

pub fn uid_of(user: &str) -> Option<u32> {
    let c = CString::new(user).ok()?;
    // SAFETY: valid C string and out-parameters.
    passwd(|p, b, n, r| unsafe { libc::getpwnam_r(c.as_ptr(), p, b, n, r) }).map(|p| p.1)
}

pub fn name_of(uid: u32) -> Option<String> {
    // SAFETY: valid out-parameters.
    passwd(|p, b, n, r| unsafe { libc::getpwuid_r(uid, p, b, n, r) }).map(|p| p.0)
}

fn lid_closed() -> bool {
    fs::read_dir("/proc/acpi/button/lid")
        .into_iter()
        .flatten()
        .flatten()
        .any(|e| fs::read_to_string(e.path().join("state")).is_ok_and(|s| s.contains("closed")))
}

/// Whether the camera sits behind a closed lid. Only a built-in one can.
pub fn camera_covered(built_in: bool) -> bool {
    built_in && lid_closed()
}

/// Whether an account may change settings that affect everyone, by polkit's rule on Debian and Ubuntu.
pub fn is_admin(uid: u32) -> bool {
    if uid == 0 {
        return true;
    }
    let Some(user) = name_of(uid).and_then(|n| CString::new(n).ok()) else { return false };
    let mut groups = vec![0 as libc::gid_t; 1024];
    let mut n = groups.len() as libc::c_int;
    // SAFETY: `n` is the capacity of `groups`; the primary group is filled in by the call.
    if unsafe { libc::getgrouplist(user.as_ptr(), libc::gid_t::MAX, groups.as_mut_ptr(), &mut n) } < 0 {
        return false;
    }
    groups.truncate(n.max(0) as usize);
    [c"sudo", c"admin"].iter().any(|g| {
        // SAFETY: valid C string; the result is read before any other group call.
        let gid = unsafe { libc::getgrnam(g.as_ptr()).as_ref().map(|g| g.gr_gid) };
        gid.is_some_and(|gid| groups.contains(&gid))
    })
}

/// One entry of systemd's login session list.
#[derive(Debug, Default, PartialEq)]
pub struct Login {
    id: String,
    uid: Option<u32>,
    remote: bool,
    active: bool,
    seat: bool,
    /// A person's session, not the background manager systemd lists beside it.
    person: bool,
    closing: bool,
}

fn parse_login(id: &str, text: &str) -> Login {
    let get = |k: &str| text.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix('=')).unwrap_or("");
    Login {
        id: id.to_string(),
        uid: get("UID").parse().ok(),
        // Anything but a clear "no" counts as remote.
        remote: get("REMOTE") != "0",
        active: get("ACTIVE") == "1",
        seat: !get("SEAT").is_empty(),
        person: get("CLASS").starts_with("user"),
        closing: get("STATE") == "closing",
    }
}

pub fn logins() -> Vec<Login> {
    fs::read_dir("/run/systemd/sessions")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| Some(parse_login(e.file_name().to_str()?, &fs::read_to_string(e.path()).ok()?)))
        .collect()
}

/// Where in the system a process runs, from its control group.
#[derive(Debug, PartialEq)]
enum Place<'a> {
    /// Started inside one login session.
    Session(u32, &'a str),
    /// Started by the user's own service manager, as desktop apps are.
    Manager(u32),
    Elsewhere,
}

/// Reads only the exact paths logind makes, because users can name their own units freely.
fn place(cgroup: &str) -> Place<'_> {
    let Some(path) = cgroup.lines().find_map(|l| l.strip_prefix("0::/user.slice/user-")) else {
        return Place::Elsewhere;
    };
    let Some((uid, rest)) = path.split_once(".slice/") else { return Place::Elsewhere };
    let Ok(uid) = uid.parse::<u32>() else { return Place::Elsewhere };
    let unit = rest.split('/').next().unwrap_or("").trim();
    if unit == format!("user@{uid}.service") {
        return Place::Manager(uid);
    }
    match unit.strip_prefix("session-").and_then(|u| u.strip_suffix(".scope")) {
        Some(id) => Place::Session(uid, id),
        None => Place::Elsewhere,
    }
}

pub fn cgroup(pid: i32) -> String {
    fs::read_to_string(format!("/proc/{pid}/cgroup")).unwrap_or_default()
}

/// Whether a process belongs to `uid` sitting at this computer.
///
/// Used where a yes gives rights to whoever asked. In doubt the answer is no and
/// the password prompt follows.
pub fn sits_here(uid: u32, cgroup: &str, logins: &[Login]) -> bool {
    let own = || logins.iter().filter(|l| l.uid == Some(uid) && l.person && !l.closing);
    let here = |l: &Login| !l.remote && l.active && l.seat;
    match place(cgroup) {
        Place::Session(owner, id) => owner == uid && own().any(|l| l.id == id && here(l)),
        // Apps of a remote login look the same as local ones here, so any remote login rules it out.
        Place::Manager(owner) => owner == uid && own().any(here) && own().all(|l| !l.remote),
        Place::Elsewhere => false,
    }
}

/// Whether a login program was started from a remote session.
pub fn in_remote_session(cgroup: &str, logins: &[Login]) -> bool {
    match place(cgroup) {
        Place::Session(_, id) => !logins.iter().any(|l| l.id == id && !l.remote),
        _ => false,
    }
}

/// Whether the user is already logged in, locally or remotely.
pub fn logged_in(uid: u32, logins: &[Login]) -> bool {
    logins.iter().any(|l| l.uid == Some(uid) && l.person && !l.closing)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOCAL: &str = "UID=1000\nACTIVE=1\nSTATE=active\nREMOTE=0\nCLASS=user\nSEAT=seat0\n";
    const MANAGER: &str = "UID=1000\nACTIVE=1\nSTATE=active\nREMOTE=0\nCLASS=manager\n";
    const SSH: &str = "UID=1000\nACTIVE=1\nSTATE=active\nREMOTE=1\nCLASS=user\n";
    const APP: &str = "0::/user.slice/user-1000.slice/user@1000.service/app.slice/vte-spawn.scope\n";

    fn list(l: &[(&str, &str)]) -> Vec<Login> {
        l.iter().map(|(id, t)| parse_login(id, t)).collect()
    }

    #[test]
    fn a_desktop_and_a_console_user_sit_here() {
        let l = list(&[("1", MANAGER), ("91", LOCAL)]);
        assert!(sits_here(1000, APP, &l));
        assert!(sits_here(1000, "0::/user.slice/user-1000.slice/session-91.scope\n", &l));
    }

    #[test]
    fn ssh_never_counts_as_sitting_here() {
        let l = list(&[("1", MANAGER), ("91", LOCAL), ("95", SSH)]);
        // Directly, through the user's service manager, and with a unit named like a local session.
        assert!(!sits_here(1000, "0::/user.slice/user-1000.slice/session-95.scope\n", &l));
        assert!(!sits_here(1000, "0::/user.slice/user-1000.slice/user@1000.service/app.slice/run-u7.service\n", &l));
        assert!(!sits_here(1000, "0::/user.slice/user-1000.slice/user@1000.service/app.slice/session-91.scope\n", &l));
        // Only a manager session beside the remote one.
        assert!(!sits_here(1000, APP, &list(&[("1", MANAGER), ("95", SSH)])));
        // The remote session has ended but its process lives on.
        assert!(!sits_here(1000, "0::/user.slice/user-1000.slice/session-95.scope\n", &list(&[("91", LOCAL)])));
    }

    #[test]
    fn other_accounts_and_background_services_never_sit_here() {
        let l = list(&[("91", LOCAL), ("7", &LOCAL.replace("1000", "1001"))]);
        assert!(!sits_here(1000, "0::/user.slice/user-1001.slice/session-7.scope\n", &l));
        assert!(!sits_here(1000, "0::/user.slice/user-1001.slice/user@1001.service/app.slice/x.scope\n", &l));
        for c in ["0::/system.slice/cron.service\n", "0::/system.slice/www.service\n", "0::/\n", ""] {
            assert!(!sits_here(1000, c, &l), "{c}");
        }
        // Someone else is using the screen right now.
        assert!(!sits_here(1000, APP, &list(&[("91", &LOCAL.replace("ACTIVE=1", "ACTIVE=0"))])));
    }

    #[test]
    fn the_keyring_password_is_for_the_first_login_only() {
        assert!(!logged_in(1000, &list(&[("1", MANAGER)])));
        assert!(!logged_in(1000, &list(&[("91", &LOCAL.replace("STATE=active", "STATE=closing"))])));
        assert!(logged_in(1000, &list(&[("91", LOCAL)])));
        assert!(logged_in(1000, &list(&[("95", SSH)])));
    }

    #[test]
    fn login_programs_inside_ssh_are_remote() {
        let l = list(&[("91", LOCAL), ("95", SSH)]);
        assert!(in_remote_session("0::/user.slice/user-1000.slice/session-95.scope\n", &l));
        assert!(!in_remote_session("0::/user.slice/user-1000.slice/session-91.scope\n", &l));
        assert!(!in_remote_session("0::/system.slice/gdm.service\n", &l));
    }

    #[test]
    fn looks_up_users() {
        assert_eq!(uid_of("root"), Some(0));
        assert_eq!(name_of(0).as_deref(), Some("root"));
        assert_eq!(uid_of("no-such-user-here"), None);
        assert!(is_admin(0));
        assert!(!is_admin(65534));
    }
}
