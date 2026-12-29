//! PAM module for Sapa.
//!
//! It has no camera or recognition code: it asks the Sapa service over a socket.
//! Every problem ends in `PAM_IGNORE`, which lets the password prompt follow, so a
//! broken camera, a missing service or a bug here can never lock anyone out.

use libc::{c_char, c_int, c_void};
use std::ffi::{CStr, CString};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::panic::catch_unwind;
use std::time::Duration;

const SOCKET: &str = "/run/sapa/sapa.sock";

const PAM_SUCCESS: c_int = 0;
const PAM_IGNORE: c_int = 25;
const PAM_SERVICE: c_int = 1;
const PAM_TTY: c_int = 3;
const PAM_RHOST: c_int = 4;
const PAM_CONV: c_int = 5;
const PAM_AUTHTOK: c_int = 6;
const PAM_RUSER: c_int = 8;
const PAM_TEXT_INFO: c_int = 4;
const PAM_SILENT: c_int = 0x8000;
const PAM_UPDATE_AUTHTOK: c_int = 0x2000;

#[repr(C)]
struct Message {
    style: c_int,
    msg: *const c_char,
}
#[repr(C)]
struct Response {
    resp: *mut c_char,
    retcode: c_int,
}
#[repr(C)]
struct Conv {
    conv: Option<unsafe extern "C" fn(c_int, *mut *const Message, *mut *mut Response, *mut c_void) -> c_int>,
    data: *mut c_void,
}
#[repr(C)]
pub struct Handle {
    _private: [u8; 0],
}

#[link(name = "pam")]
unsafe extern "C" {
    fn pam_get_item(h: *const Handle, item: c_int, out: *mut *const c_void) -> c_int;
    fn pam_set_item(h: *mut Handle, item: c_int, value: *const c_void) -> c_int;
    fn pam_get_user(h: *mut Handle, user: *mut *const c_char, prompt: *const c_char) -> c_int;
    fn pam_set_data(
        h: *mut Handle,
        name: *const c_char,
        data: *mut c_void,
        cleanup: Option<unsafe extern "C" fn(*mut Handle, *mut c_void, c_int)>,
    ) -> c_int;
    fn pam_get_data(h: *const Handle, name: *const c_char, data: *mut *const c_void) -> c_int;
}

/// Set once a face was accepted, so our own keyring password is not learned back.
const BY_FACE: &CStr = c"sapa_by_face";
/// Set once a face check ended without a yes.
const NOT_BY_FACE: &CStr = c"sapa_not_by_face";
/// The password that was typed, until the login turns out to have worked.
const TYPED: &CStr = c"sapa_typed";

struct Pam(*mut Handle);

impl Pam {
    fn bytes(&self, item: c_int) -> Option<Vec<u8>> {
        let mut p: *const c_void = std::ptr::null();
        // SAFETY: libpam returns a pointer to a C string for these items, or null.
        unsafe {
            if pam_get_item(self.0, item, &mut p) != PAM_SUCCESS || p.is_null() {
                return None;
            }
            Some(CStr::from_ptr(p as *const c_char).to_bytes().to_vec())
        }
    }

    fn text(&self, item: c_int) -> Option<String> {
        String::from_utf8(self.bytes(item)?).ok()
    }

    fn user(&self) -> Option<String> {
        let mut p: *const c_char = std::ptr::null();
        // SAFETY: valid out-pointer; the string belongs to libpam.
        unsafe {
            if pam_get_user(self.0, &mut p, std::ptr::null()) != PAM_SUCCESS || p.is_null() {
                return None;
            }
            CStr::from_ptr(p).to_str().ok().map(String::from)
        }
    }

    fn mark(&self, name: &'static CStr) {
        // SAFETY: the marker is a static string and needs no cleanup.
        unsafe { pam_set_data(self.0, name.as_ptr(), name.as_ptr() as *mut c_void, None) };
    }

    fn data(&self, name: &CStr) -> Option<*const c_void> {
        let mut p: *const c_void = std::ptr::null();
        // SAFETY: valid out-pointer.
        (unsafe { pam_get_data(self.0, name.as_ptr(), &mut p) } == PAM_SUCCESS && !p.is_null()).then_some(p)
    }

    fn marked(&self, name: &CStr) -> bool {
        self.data(name).is_some()
    }

    /// Keeps the typed password inside libpam, which wipes it at the end or when it is replaced.
    fn keep(&self, secret: Option<Vec<u8>>) {
        let p = secret.map_or(std::ptr::null_mut(), |s| Box::into_raw(Box::new(s)));
        // SAFETY: `forget` takes the box back exactly once. If libpam did not take it, we do.
        unsafe {
            if pam_set_data(self.0, TYPED.as_ptr(), p as *mut c_void, Some(forget)) != PAM_SUCCESS {
                forget(self.0, p as *mut c_void, 0);
            }
        }
    }

    /// Forgets how an earlier attempt with the same handle ended.
    fn start_over(&self) {
        self.keep(None);
        for name in [BY_FACE, NOT_BY_FACE] {
            // SAFETY: an empty entry without cleanup.
            unsafe { pam_set_data(self.0, name.as_ptr(), std::ptr::null_mut(), None) };
        }
    }

    fn say(&self, flags: c_int, text: &str) {
        if flags & PAM_SILENT != 0 {
            return;
        }
        let Ok(text) = CString::new(text) else { return };
        let mut p: *const c_void = std::ptr::null();
        // SAFETY: PAM_CONV yields a pam_conv struct; the reply is allocated by the application
        // with malloc and must be freed by us.
        unsafe {
            if pam_get_item(self.0, PAM_CONV, &mut p) != PAM_SUCCESS || p.is_null() {
                return;
            }
            let conv = &*(p as *const Conv);
            let Some(f) = conv.conv else { return };
            let m = Message { style: PAM_TEXT_INFO, msg: text.as_ptr() };
            let mut list = &m as *const Message;
            let mut r: *mut Response = std::ptr::null_mut();
            if f(1, &mut list, &mut r, conv.data) == PAM_SUCCESS && !r.is_null() {
                libc::free((*r).resp as *mut c_void);
                libc::free(r as *mut c_void);
            }
        }
    }
}

/// # Safety
/// `data` is null or comes from `Pam::keep`.
unsafe extern "C" fn forget(_: *mut Handle, data: *mut c_void, _: c_int) {
    if !data.is_null() {
        wipe(&mut unsafe { Box::from_raw(data as *mut Vec<u8>) });
    }
}

fn field(s: &str) -> bool {
    !s.is_empty() && s.len() < 256 && !s.contains(['\t', '\n', '\0'])
}

fn connect(timeout: u64) -> Option<UnixStream> {
    let s = UnixStream::connect(SOCKET).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(timeout))).ok()?;
    s.set_write_timeout(Some(Duration::from_secs(2))).ok()?;
    Some(s)
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 || !s.is_ascii() {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

fn wipe(b: &mut [u8]) {
    for x in b {
        // SAFETY: plain write to owned memory.
        unsafe { std::ptr::write_volatile(x, 0) };
    }
}

fn explain(reason: &str) -> Option<&'static str> {
    Some(match reason {
        "mismatch" => "Face not recognised",
        "no-face" => "No face in view",
        "no-light" => "The infrared light did not come on",
        "locked" => "Too many failed face checks, use your password once",
        "programs" => "Programs may not ask for your face, see the Sapa app",
        "no-window" => "A program asks for this, and Sapa found no screen to ask you on",
        "no-answer" => "Nobody answered in the Sapa window",
        "declined" => "Declined in the Sapa window",
        "remote" => "Your face counts only at this computer, and not during a remote login",
        "camera-busy" => "The infrared camera is in use",
        "camera-missing" => "The infrared camera is not available",
        _ => return None,
    })
}

fn uid_of(user: &str) -> Option<u32> {
    let name = CString::new(user).ok()?;
    let mut buf = vec![0 as c_char; 16384];
    // SAFETY: zeroed passwd is a valid out-parameter; its strings live in `buf`.
    unsafe {
        let mut pw: libc::passwd = std::mem::zeroed();
        let mut found = std::ptr::null_mut();
        let r = libc::getpwnam_r(name.as_ptr(), &mut pw, buf.as_mut_ptr(), buf.len(), &mut found);
        (r == 0 && !found.is_null()).then_some(pw.pw_uid)
    }
}

/// Who is at the other end of a socket.
fn socket_peer(fd: c_int) -> Option<(u32, i32)> {
    // SAFETY: ucred is plain data and `len` is its size.
    unsafe {
        let mut c: libc::ucred = std::mem::zeroed();
        let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
        let r = libc::getsockopt(fd, libc::SOL_SOCKET, libc::SO_PEERCRED, &mut c as *mut _ as *mut c_void, &mut len);
        (r == 0 && c.pid > 0).then_some((c.uid, c.pid))
    }
}

/// The account and process that asked for this check; process 0 means this very one.
///
/// A face is checked without its owner doing anything, so the owner must also be
/// the one asking. Otherwise one account could act with another person's face.
fn origin(pam: &Pam, service: &str) -> Option<(u32, i32)> {
    // SAFETY: always succeeds.
    let real = unsafe { libc::getuid() };
    match service {
        // Newer polkit starts its helper as root for whoever connects; that socket is descriptor 0.
        // The older helper is setuid, and there descriptor 0 belongs to the caller and proves nothing.
        "polkit-1" if real == 0 => socket_peer(0),
        "polkit-1" => Some((real, 0)),
        "sudo" | "sudo-i" | "doas" => match pam.text(PAM_RUSER).filter(|u| !u.is_empty()) {
            Some(caller) => Some((uid_of(&caller)?, 0)),
            None => (real != 0).then_some((real, 0)),
        },
        // su checks the account being entered, never the one that asks.
        "su" | "su-l" | "runuser" | "runuser-l" => None,
        _ => Some((real, 0)),
    }
}

/// Text consoles are named tty1, tty2 and so on. Serial lines and web terminals are not.
fn console(tty: &str) -> bool {
    let name = tty.strip_prefix("/dev/").unwrap_or(tty);
    name.strip_prefix("tty").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

fn face(pam: &Pam, flags: c_int) -> Option<()> {
    let (user, service) = (pam.user()?, pam.text(PAM_SERVICE)?);
    let rhost = pam.bytes(PAM_RHOST).unwrap_or_default();
    if !field(&user) || !field(&service) || !matches!(rhost.as_slice(), b"" | b"localhost" | b"127.0.0.1" | b"::1") {
        return None;
    }
    if service == "login" && !console(&pam.text(PAM_TTY)?) {
        return None;
    }
    let (uid, pid) = origin(pam, &service)?;
    let mut s = connect(9)?;
    s.write_all(format!("AUTH\t{service}\t{user}\t{uid}\t{pid}\n").as_bytes()).ok()?;
    let wait = s.try_clone().ok()?;
    let mut window = false;
    for line in BufReader::new(s).lines() {
        let mut line = line.ok()?;
        match line.split_once(' ').unwrap_or((&line, "")) {
            // The service asks a person first. Its own limit is a minute, after a minute for others.
            ("ASK", _) => {
                window = true;
                wait.set_read_timeout(Some(Duration::from_secs(140))).ok()?;
                // Anything said to polkit opens the desktop's dialog, which would cover the window.
                if service != "polkit-1" {
                    pam.say(flags, "Waiting for a yes in the Sapa window");
                }
            }
            ("WAIT", _) if window => {}
            ("WAIT", _) => pam.say(flags, "Look at the camera"),
            ("OK", secret) => {
                if secret != "-" {
                    if let Some(mut b) = unhex(secret).filter(|b| !b.contains(&0)) {
                        b.push(0);
                        // SAFETY: NUL-terminated buffer; libpam copies it.
                        unsafe { pam_set_item(pam.0, PAM_AUTHTOK, b.as_ptr() as *const c_void) };
                        wipe(&mut b);
                    }
                }
                pam.mark(BY_FACE);
                // SAFETY: overwriting with ASCII zeros keeps the string valid.
                wipe(unsafe { line.as_bytes_mut() });
                return Some(());
            }
            (_, reason) => {
                if let Some(t) = explain(reason) {
                    pam.say(flags, t);
                }
                return None;
            }
        }
    }
    None
}

/// Tells the service that the user got in without a face. That lifts a lockout, and the password
/// keeps the keyring opening after it was changed.
fn report(pam: &Pam, secret: Option<&[u8]>) -> Option<()> {
    // SAFETY: always succeeds.
    if pam.marked(BY_FACE) || unsafe { libc::geteuid() } != 0 {
        return None;
    }
    let (user, service) = (pam.user()?, pam.text(PAM_SERVICE)?);
    if !field(&user) || !field(&service) {
        return None;
    }
    let mut line = format!("PASS\t{service}\t{user}").into_bytes();
    if let Some(secret) = secret.filter(|s| !s.is_empty() && s.len() < 2048) {
        line.push(b'\t');
        for b in secret {
            line.extend_from_slice(format!("{b:02x}").as_bytes());
        }
    }
    line.push(b'\n');
    if let Some(mut s) = connect(1) {
        let _ = s.write_all(&line);
        let _ = BufReader::new(s).read_line(&mut String::new());
    }
    wipe(&mut line);
    Some(())
}

/// For places that are reached only with a correct password.
fn password_accepted(pam: &Pam) -> Option<()> {
    let mut secret = pam.bytes(PAM_AUTHTOK)?;
    report(pam, Some(&secret));
    wipe(&mut secret);
    Some(())
}

/// The account stage: the program goes on only after a login went through.
///
/// Some programs run it without any login, cron for one. So it counts only where a face check came
/// first and did not succeed.
fn let_in_otherwise(pam: &Pam) -> Option<()> {
    if !pam.marked(NOT_BY_FACE) {
        return None;
    }
    // SAFETY: the entry was made by `keep` and stays until it is replaced below.
    let typed = pam.data(TYPED).map(|p| unsafe { &*(p as *const Vec<u8>) });
    report(pam, typed.map(Vec::as_slice));
    pam.keep(None);
    Some(())
}

/// What this line in the login settings is for.
#[derive(Debug, PartialEq)]
enum Job {
    CheckFace,
    /// Runs only after a correct password.
    PasswordAccepted,
    /// Runs after any password, right or wrong. The account stage follows if it was right.
    PasswordTyped,
}

fn job(argc: c_int, argv: *const *const c_char) -> Job {
    // SAFETY: libpam passes `argc` valid C strings.
    let has = |w: &[u8]| (0..argc.max(0) as usize).any(|i| unsafe { CStr::from_ptr(*argv.add(i)) }.to_bytes() == w);
    if has(b"password-accepted") {
        Job::PasswordAccepted
    } else if has(b"password-typed") {
        Job::PasswordTyped
    } else {
        Job::CheckFace
    }
}

/// # Safety
/// Called by libpam with a valid handle and argument list.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pam_sm_authenticate(
    h: *mut Handle,
    flags: c_int,
    argc: c_int,
    argv: *const *const c_char,
) -> c_int {
    catch_unwind(|| {
        let pam = Pam(h);
        match job(argc, argv) {
            Job::PasswordAccepted => {
                password_accepted(&pam);
                return PAM_IGNORE;
            }
            Job::PasswordTyped => {
                if pam.marked(NOT_BY_FACE) {
                    pam.keep(pam.bytes(PAM_AUTHTOK));
                }
                return PAM_IGNORE;
            }
            Job::CheckFace => pam.start_over(),
        }
        if face(&pam, flags).is_some() {
            PAM_SUCCESS
        } else {
            pam.mark(NOT_BY_FACE);
            PAM_IGNORE
        }
    })
    .unwrap_or(PAM_IGNORE)
}

/// # Safety
/// Called by libpam.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pam_sm_setcred(_: *mut Handle, _: c_int, _: c_int, _: *const *const c_char) -> c_int {
    PAM_SUCCESS
}

/// # Safety
/// Called by libpam with a valid handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pam_sm_acct_mgmt(h: *mut Handle, _: c_int, _: c_int, _: *const *const c_char) -> c_int {
    catch_unwind(|| {
        let_in_otherwise(&Pam(h));
        PAM_IGNORE
    })
    .unwrap_or(PAM_IGNORE)
}

/// Runs when a new password is about to be written, or just was.
///
/// # Safety
/// Called by libpam with a valid handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pam_sm_chauthtok(h: *mut Handle, flags: c_int, _: c_int, _: *const *const c_char) -> c_int {
    catch_unwind(|| {
        if flags & PAM_UPDATE_AUTHTOK != 0 {
            password_accepted(&Pam(h));
        }
        PAM_IGNORE
    })
    .unwrap_or(PAM_IGNORE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_fields_that_would_break_the_protocol() {
        assert!(field("gdm-password") && field("budi"));
        assert!(!field("") && !field("a\tb") && !field("a\nb"));
    }

    #[test]
    fn only_real_consoles_count() {
        assert!(console("tty1") && console("/dev/tty12"));
        for t in ["", "tty", "ttyS0", "pts/3", "/dev/pts/0", "console", "tty1x"] {
            assert!(!console(t), "{t}");
        }
    }

    #[test]
    fn decodes_passwords() {
        assert_eq!(unhex("70c3a4"), Some("pä".as_bytes().to_vec()));
        assert_eq!(unhex("7"), None);
        assert_eq!(unhex("-"), None);
    }
}
