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
const PAM_RHOST: c_int = 4;
const PAM_CONV: c_int = 5;
const PAM_AUTHTOK: c_int = 6;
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

struct Pam(*mut Handle);

impl Pam {
    fn text(&self, item: c_int) -> Option<String> {
        let mut p: *const c_void = std::ptr::null();
        // SAFETY: libpam returns a pointer to a C string for these items, or null.
        unsafe {
            if pam_get_item(self.0, item, &mut p) != PAM_SUCCESS || p.is_null() {
                return None;
            }
            CStr::from_ptr(p as *const c_char).to_str().ok().map(String::from)
        }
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
        "camera-busy" => "The infrared camera is in use",
        "camera-missing" => "The infrared camera is not available",
        _ => return None,
    })
}

fn face(pam: &Pam, flags: c_int) -> Option<()> {
    let (user, service) = (pam.user()?, pam.text(PAM_SERVICE)?);
    let rhost = pam.text(PAM_RHOST).unwrap_or_default();
    if !field(&user) || !field(&service) || !matches!(rhost.as_str(), "" | "localhost" | "127.0.0.1" | "::1") {
        return None;
    }
    let mut s = connect(9)?;
    s.write_all(format!("AUTH\t{service}\t{user}\n").as_bytes()).ok()?;
    for line in BufReader::new(s).lines() {
        let mut line = line.ok()?;
        match line.split_once(' ').unwrap_or((&line, "")) {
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
                // SAFETY: the marker is a static string and needs no cleanup.
                unsafe { pam_set_data(pam.0, BY_FACE.as_ptr(), BY_FACE.as_ptr() as *mut c_void, None) };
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

/// Reports an accepted password, which lifts a lockout and keeps the keyring password current.
fn password_accepted(pam: &Pam) -> Option<()> {
    let mut p: *const c_void = std::ptr::null();
    // SAFETY: valid out-pointer.
    if unsafe { pam_get_data(pam.0, BY_FACE.as_ptr(), &mut p) } == PAM_SUCCESS && !p.is_null() {
        return None;
    }
    // SAFETY: always succeeds.
    if unsafe { libc::geteuid() } != 0 {
        return None;
    }
    let (user, service) = (pam.user()?, pam.text(PAM_SERVICE)?);
    let mut secret = pam.text(PAM_AUTHTOK)?.into_bytes();
    if field(&user) && field(&service) && !secret.is_empty() && secret.len() < 2048 {
        let mut line = format!("PASS\t{service}\t{user}\t").into_bytes();
        for b in &secret {
            line.extend_from_slice(format!("{b:02x}").as_bytes());
        }
        line.push(b'\n');
        if let Some(mut s) = connect(1) {
            let _ = s.write_all(&line);
            let _ = BufReader::new(s).read_line(&mut String::new());
        }
        wipe(&mut line);
    }
    wipe(&mut secret);
    Some(())
}

fn wants_password_mode(argc: c_int, argv: *const *const c_char) -> bool {
    // SAFETY: libpam passes `argc` valid C strings.
    (0..argc.max(0) as usize).any(|i| unsafe { CStr::from_ptr(*argv.add(i)) }.to_bytes() == b"password-accepted")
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
        if wants_password_mode(argc, argv) {
            password_accepted(&pam);
            return PAM_IGNORE;
        }
        if face(&pam, flags).is_some() {
            PAM_SUCCESS
        } else {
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

/// Runs after a password change went through.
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
    fn decodes_passwords() {
        assert_eq!(unhex("70c3a4"), Some("pä".as_bytes().to_vec()));
        assert_eq!(unhex("7"), None);
        assert_eq!(unhex("-"), None);
    }
}
