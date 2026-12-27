//! Users, login sessions and the laptop lid.

use std::ffi::{CStr, CString};
use std::fs;
use std::path::Path;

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

/// Whether the camera sits behind a closed lid. A plugged-in camera still sees the user.
pub fn camera_covered(port: &str) -> bool {
    let removable = fs::read_to_string(format!("/sys/bus/usb/devices/{port}/removable")).unwrap_or_default();
    removable.trim() != "removable" && lid_closed()
}

#[derive(Debug, Default, PartialEq)]
struct LoginSession {
    uid: Option<u32>,
    remote: bool,
}

fn parse_session(text: &str) -> LoginSession {
    let get = |k: &str| text.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix('='));
    LoginSession { uid: get("UID").and_then(|v| v.parse().ok()), remote: get("REMOTE") == Some("1") }
}

/// The login session a process runs in, from its cgroup path.
fn session_id(cgroup: &str) -> Option<&str> {
    cgroup.split('/').find_map(|p| p.trim().strip_prefix("session-")?.strip_suffix(".scope"))
}

/// Whether the request comes from someone who is not sitting at this computer.
pub fn is_remote(pid: i32, uid: u32) -> bool {
    let dir = Path::new("/run/systemd/sessions");
    let cgroup = fs::read_to_string(format!("/proc/{pid}/cgroup")).unwrap_or_default();
    if let Some(id) = session_id(&cgroup) {
        if let Ok(t) = fs::read_to_string(dir.join(id)) {
            return parse_session(&t).remote;
        }
    }
    let own: Vec<LoginSession> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| Some(parse_session(&fs::read_to_string(e.path()).ok()?)))
        .filter(|s| s.uid == Some(uid))
        .collect();
    // No session at all is the login screen after boot.
    !own.is_empty() && own.iter().all(|s| s.remote)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_session_files_and_cgroups() {
        let s = parse_session("# comment\nUID=1000\nUSER=a\nACTIVE=1\nREMOTE=1\n");
        assert_eq!(s, LoginSession { uid: Some(1000), remote: true });
        assert!(!parse_session("UID=1000\nREMOTE=0").remote);
        assert_eq!(session_id("0::/user.slice/user-1000.slice/session-12.scope\n"), Some("12"));
        assert_eq!(session_id("0::/user.slice/user-1000.slice/user@1000.service/app.slice"), None);
    }

    #[test]
    fn looks_up_users() {
        assert_eq!(uid_of("root"), Some(0));
        assert_eq!(name_of(0).as_deref(), Some("root"));
        assert_eq!(uid_of("no-such-user-here"), None);
    }
}
