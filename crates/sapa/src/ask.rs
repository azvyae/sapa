//! The window that asks before a face is checked for a program.
//!
//! The service has no screen. It connects to a socket on which systemd starts `sapa window`, which
//! connects to the person's screen, gives up all rights and becomes the window. The window runs as
//! an account of its own, so programs of the person can neither press its slider from inside nor
//! answer in its place. Whether the slider was moved by hand is checked here, not there.

use crate::auth::Refusal;
use crate::keys::{self, Presses};
use crate::{hand, sys};
use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, IntoRawFd};
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::time::{Duration, Instant};

const SOCKET: &str = "/run/sapa/window.sock";
const PROGRAM: &str = "/usr/share/sapa/window";
/// How long the window stays without an answer.
pub const PATIENCE: Duration = Duration::from_secs(60);
/// How long it may take to appear.
const START: Duration = Duration::from_secs(10);
/// The account without any rights that every system has.
const NOBODY: u32 = 65534;

/// What the window shows.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Card {
    pub uid: u32,
    pub who: String,
    pub what: String,
    pub why: Option<String>,
    pub folder: Option<String>,
    pub seconds: u64,
}

#[derive(Debug, PartialEq)]
enum Answer {
    Ready,
    /// The slider arrived, after this long.
    Yes(Duration),
    No,
}

fn parse(line: &str) -> Option<Answer> {
    match line.split_once(' ').unwrap_or((line, "")) {
        ("ready", _) => Some(Answer::Ready),
        ("yes", ms) => Some(Answer::Yes(Duration::from_millis(ms.parse().ok()?))),
        ("no", _) => Some(Answer::No),
        _ => None,
    }
}

pub struct Window {
    s: UnixStream,
    unread: Vec<u8>,
    until: Instant,
    ready: bool,
}

impl Window {
    pub fn open(card: &Card) -> Result<Self> {
        let mut s = UnixStream::connect(SOCKET)?;
        s.set_read_timeout(Some(Duration::from_millis(100)))?;
        s.set_write_timeout(Some(Duration::from_secs(2)))?;
        s.write_all(format!("{}\n", serde_json::to_string(card)?).as_bytes())?;
        Ok(Self { s, unread: Vec::new(), until: Instant::now() + PATIENCE + START, ready: false })
    }

    /// One answer, or none yet. An error once the window is gone.
    fn next(&mut self) -> Result<Option<Answer>, Refusal> {
        if !self.unread.contains(&b'\n') {
            let mut b = [0u8; 256];
            match self.s.read(&mut b) {
                Ok(0) => return Err(Refusal::NoWindow),
                Ok(n) => self.unread.extend_from_slice(&b[..n]),
                Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
                Err(_) => return Err(Refusal::NoWindow),
            }
        }
        let Some(end) = self.unread.iter().position(|b| *b == b'\n') else { return Ok(None) };
        let line: Vec<u8> = self.unread.drain(..=end).collect();
        Ok(parse(String::from_utf8_lossy(&line).trim()))
    }

    /// Waits until the person moved the slider, with their own hand.
    pub fn wait(&mut self, presses: &Presses, gone: &dyn Fn() -> bool) -> Result<(), Refusal> {
        let start = Instant::now() + START;
        loop {
            if gone() {
                return Err(Refusal::Cancelled);
            }
            if !self.ready && Instant::now() > start {
                return Err(Refusal::NoWindow);
            }
            if Instant::now() > self.until {
                return Err(Refusal::NoAnswer);
            }
            match self.next()? {
                Some(Answer::Ready) => {
                    self.ready = true;
                    self.until = Instant::now() + PATIENCE;
                }
                Some(Answer::Yes(slide)) => {
                    if hand::moved(&presses.list(), keys::now(), slide) {
                        return Ok(());
                    }
                    eprintln!("the slider moved, but no mouse, touchpad or keyboard did");
                    self.say("again", "That did not come from your mouse, touchpad or keyboard.");
                }
                Some(Answer::No) => return Err(Refusal::Declined),
                None => {}
            }
        }
    }

    /// Whether the person closed the window, during a scan.
    pub fn closed(&self) -> bool {
        let mut b = [0u8; 1];
        // SAFETY: one-byte buffer.
        let r =
            unsafe { libc::recv(self.s.as_raw_fd(), b.as_mut_ptr() as *mut _, 1, libc::MSG_PEEK | libc::MSG_DONTWAIT) };
        r >= 0 || std::io::Error::last_os_error().kind() != std::io::ErrorKind::WouldBlock
    }

    /// `look`, `done`, or `again` with a reason.
    pub fn say(&mut self, state: &str, text: &str) {
        let _ = self.s.write_all(format!("{}\n", serde_json::json!({"state": state, "text": text})).as_bytes());
        // Another try deserves some time.
        self.until = self.until.max(Instant::now() + PATIENCE / 3);
    }
}

/// Connects to the screen of an account, with that account's own rights.
fn screen(uid: u32) -> Result<UnixStream> {
    let dir = format!("/run/user/{uid}");
    let is = |r: libc::c_int| if r == 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) };
    // SAFETY: plain system calls. This process has one thread.
    is(unsafe { libc::seteuid(uid) })?;
    let found = (0..10).find_map(|n| {
        let path = format!("{dir}/wayland-{n}");
        std::fs::symlink_metadata(&path).ok().filter(|m| m.uid() == uid)?;
        UnixStream::connect(path).ok()
    });
    // SAFETY: as above.
    is(unsafe { libc::seteuid(0) })?;
    found.context("no Wayland screen")
}

/// `sapa window`: started by systemd as root, with the service at the other end of stdin.
pub fn run() -> Result<()> {
    ensure!(sys::euid() == 0, "this command is started by the Sapa service");
    let (mut line, mut b) = (Vec::new(), [0u8; 1]);
    // Byte by byte, because what follows is for the window.
    while std::io::stdin().read(&mut b)? == 1 && b[0] != b'\n' {
        line.push(b[0]);
        ensure!(line.len() < 100_000, "request too long");
    }
    let card: Card = serde_json::from_slice(&line)?;
    let Ok(screen) = screen(card.uid) else {
        eprintln!("account {} has no Wayland screen, so nobody can be asked", card.uid);
        return Ok(());
    };
    let fd = screen.into_raw_fd();
    // SAFETY: plain system calls on a descriptor we own.
    unsafe {
        if libc::fcntl(fd, libc::F_SETFD, 0) != 0
            || libc::setgroups(0, std::ptr::null()) != 0
            || libc::setresgid(NOBODY, NOBODY, NOBODY) != 0
            || libc::setresuid(NOBODY, NOBODY, NOBODY) != 0
        {
            bail!("could not give up root: {}", std::io::Error::last_os_error());
        }
    }
    let e = Command::new("/usr/bin/python3")
        .args(["-I", PROGRAM])
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", "/nonexistent")
        .env("LANG", "C.UTF-8")
        .env("WAYLAND_SOCKET", fd.to_string())
        .env("GDK_BACKEND", "wayland")
        .env("GSK_RENDERER", "cairo")
        .env("GTK_A11Y", "none")
        .env("GSETTINGS_BACKEND", "memory")
        .env("SAPA_CARD", String::from_utf8_lossy(&line).as_ref())
        .exec();
    Err(e).context("start the window")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::Key;

    fn pair() -> (Window, UnixStream) {
        let (s, other) = UnixStream::pair().unwrap();
        s.set_read_timeout(Some(Duration::from_millis(20))).unwrap();
        (Window { s, unread: vec![], until: Instant::now() + Duration::from_secs(5), ready: false }, other)
    }

    #[test]
    fn only_a_slide_with_a_real_device_counts() {
        let (mut w, mut other) = pair();
        let presses = Presses::default();
        other.write_all(b"ready\nyes 300\n").unwrap();
        // Nothing was pressed: it stays, and the window is told why.
        let polls = std::cell::Cell::new(0);
        let gone = || polls.replace(polls.get() + 1) > 3;
        assert_eq!(w.wait(&presses, &gone), Err(Refusal::Cancelled));
        let mut b = [0u8; 200];
        let n = other.read(&mut b).unwrap();
        assert!(String::from_utf8_lossy(&b[..n]).contains(r#""state":"again""#));
        presses.add(Key::Click, keys::now());
        other.write_all(b"yes 300\n").unwrap();
        assert_eq!(w.wait(&presses, &|| false), Ok(()));
    }

    #[test]
    fn no_answer_is_a_no() {
        let presses = Presses::default();
        presses.add(Key::Click, keys::now());
        let (mut w, mut other) = pair();
        other.write_all(b"ready\nno\n").unwrap();
        assert_eq!(w.wait(&presses, &|| false), Err(Refusal::Declined));
        assert!(!w.closed());
        other.write_all(b"n").unwrap();
        assert!(w.closed());
        drop(other);
        assert_eq!(w.wait(&presses, &|| false), Err(Refusal::NoWindow));
        let (mut w, _other) = pair();
        (w.until, w.ready) = (Instant::now(), true);
        assert_eq!(w.wait(&presses, &|| false), Err(Refusal::NoAnswer));
    }

    #[test]
    fn understands_the_window() {
        assert_eq!(parse("yes 420"), Some(Answer::Yes(Duration::from_millis(420))));
        assert!(parse("yes").is_none() && parse("yes -1").is_none() && parse("").is_none());
    }
}
