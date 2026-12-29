//! The root service behind the PAM module.
//!
//! PAM modules run inside sudo, the login screen and polkit's sandboxed helper,
//! which hides `/dev`. They only talk to this socket; camera, faces and vault stay
//! here. systemd starts the service on the first connection, also before login.
//!
//! Protocol, one request per connection, fields separated by tabs:
//!   `AUTH service user origin-uid origin-pid` -> `WAIT`, then `OK hex-password`, `OK -` or `NO reason`
//!                                                `ASK` comes first if a person has to agree in a window
//!   `PASS service user hex`                   -> `DONE`, after a password was accepted
//!
//! Setuid programs and polkit's helper connect as root whoever started them, so the
//! module says who asked. That is believed from root only; pid 0 means the peer itself.

use crate::ask::{self, Card, Window};
use crate::auth::{allowed, purpose, recognise, Purpose, Refusal};
use crate::hand::{self, Process};
use crate::keys::{self, Presses};
use crate::polkit::{self, Requests};
use crate::store::{self, models_dir};
use crate::vision::Vision;
use crate::{pam, sys, vault};
use anyhow::{Context, Result};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant};

const RUN: &str = "/run/sapa";
/// Kept on disk, so switching the laptop off and on does not give new attempts.
const MISSES: &str = "/var/lib/sapa/misses";
const SOCKET: &str = "/run/sapa/sapa.sock";
/// The models take about 150 MB, so an idle service lets go of them.
const IDLE: Duration = Duration::from_secs(180);
/// Requests of ordinary accounts served at once, so none of them can use up what others need.
const MAX_OPEN: usize = 16;
/// Wrong faces in a row before only the password works.
const MAX_MISMATCHES: u32 = 5;

#[derive(Default)]
struct State {
    vision: Mutex<Option<Arc<Vision>>>,
    camera: Mutex<()>,
    /// One window at a time.
    window: Mutex<()>,
    presses: Arc<Presses>,
    requests: Arc<Requests>,
    /// Requests that were asked about once and got no yes. When they come back, somebody is typing
    /// a password, or sudo is trying again on its own.
    settled: Mutex<Vec<String>>,
    /// Commands the person typed themselves.
    typed: Mutex<Vec<String>>,
    active: AtomicUsize,
    /// Open requests that do not come from root.
    plain: AtomicUsize,
}

impl State {
    fn vision(&self) -> Result<Arc<Vision>> {
        let mut v = self.vision.lock().unwrap_or_else(|p| p.into_inner());
        if v.is_none() {
            *v = Some(Arc::new(Vision::load(&models_dir())?));
        }
        v.clone().context("models not loaded")
    }
}

struct Peer {
    pid: i32,
    uid: u32,
}

fn peer(s: &UnixStream) -> Result<Peer> {
    // SAFETY: ucred is plain data and `len` is its size.
    unsafe {
        let mut c: libc::ucred = std::mem::zeroed();
        let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
        let r =
            libc::getsockopt(s.as_raw_fd(), libc::SOL_SOCKET, libc::SO_PEERCRED, &mut c as *mut _ as *mut _, &mut len);
        if r != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        Ok(Peer { pid: c.pid, uid: c.uid })
    }
}

/// True once the program that asked is gone, e.g. the login screen moved on.
fn hung_up(s: &UnixStream) -> bool {
    let mut b = [0u8; 1];
    // SAFETY: one-byte buffer.
    let r = unsafe { libc::recv(s.as_raw_fd(), b.as_mut_ptr() as *mut _, 1, libc::MSG_PEEK | libc::MSG_DONTWAIT) };
    r == 0 || (r < 0 && std::io::Error::last_os_error().kind() != std::io::ErrorKind::WouldBlock)
}

fn misses_path(uid: u32) -> PathBuf {
    Path::new(MISSES).join(uid.to_string())
}
fn misses(uid: u32) -> u32 {
    match fs::read_to_string(misses_path(uid)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => 0,
        // A counter that cannot be read counts as full.
        r => r.ok().and_then(|s| s.trim().parse().ok()).unwrap_or(MAX_MISMATCHES),
    }
}
fn set_misses(uid: u32, n: u32) {
    if n == 0 {
        let _ = fs::remove_file(misses_path(uid));
    } else if let Err(e) = store::private_dir(MISSES).and_then(|_| Ok(fs::write(misses_path(uid), n.to_string())?)) {
        eprintln!("could not count a failed attempt: {e:#}");
    }
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn unhex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 || !s.is_ascii() {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

/// Splits a request line into command, service, user and the rest.
fn parse(line: &str) -> Option<(&str, &str, &str, Vec<&str>)> {
    let mut p = line.trim_end_matches('\n').split('\t');
    let (cmd, service, user) = (p.next()?, p.next()?, p.next()?);
    let rest: Vec<&str> = p.collect();
    (!user.is_empty() && rest.len() <= 2).then_some((cmd, service, user, rest))
}

/// Who asked, as the module reports it from a root process, or the peer itself.
fn origin(from: &Peer, rest: &[&str]) -> Option<Peer> {
    if from.uid != 0 {
        return Some(Peer { pid: from.pid, uid: from.uid });
    }
    let [uid, pid] = rest else { return None };
    let pid = pid.parse().ok().filter(|p| *p >= 0)?;
    Some(Peer { uid: uid.parse().ok()?, pid: if pid == 0 { from.pid } else { pid } })
}

fn handle(state: &State, from: Peer, mut s: UnixStream) -> Result<()> {
    s.set_read_timeout(Some(Duration::from_secs(2)))?;
    s.set_write_timeout(Some(Duration::from_secs(2)))?;
    let mut line = String::new();
    BufReader::new((&s).take(8192)).read_line(&mut line)?;
    let Some((cmd, service, user, rest)) = parse(&line) else { return Ok(()) };
    let Some(uid) = sys::uid_of(user) else {
        s.write_all(b"NO not-enrolled\n")?;
        return Ok(());
    };
    match cmd {
        "AUTH" => {
            let logins = sys::logins()?;
            let verdict = check(state, &mut s, &from, &rest, &logins, service, user, uid);
            let reply = match verdict {
                Ok(()) => {
                    // The password goes to a login program at the first login only. Later the keyring is
                    // open already, and programs of the user could wait for it at the keyring's socket.
                    let first =
                        from.uid == 0 && purpose(service) == Some(Purpose::Login) && !sys::logged_in(uid, &logins);
                    let secret = first.then(|| vault::open(uid, user));
                    match secret {
                        Some(Ok(Some(p))) => format!("OK {}\n", hex(p.bytes())),
                        Some(Err(e)) => {
                            eprintln!("keyring password for {user}: {e:#}");
                            "OK -\n".into()
                        }
                        _ => "OK -\n".into(),
                    }
                }
                // Nobody is left to read an answer.
                Err(Refusal::Cancelled) => return Ok(()),
                Err(r) => format!("NO {}\n", r.code()),
            };
            s.write_all(reply.as_bytes())?;
        }
        "PASS" if from.uid == 0 => {
            s.write_all(b"DONE\n")?;
            drop(s);
            set_misses(uid, 0);
            learn(uid, user, rest.first().copied())?;
        }
        _ => {}
    }
    Ok(())
}

/// A login screen that restarts asks again before its last scan has noticed and stopped.
const SOON: Duration = Duration::from_millis(1500);

fn take<'a>(m: &'a Mutex<()>, patience: Duration, gone: &dyn Fn() -> bool) -> Option<MutexGuard<'a, ()>> {
    let end = Instant::now() + patience;
    loop {
        match m.try_lock() {
            Ok(g) => return Some(g),
            Err(TryLockError::Poisoned(p)) => return Some(p.into_inner()),
            Err(TryLockError::WouldBlock) if Instant::now() > end || gone() => return None,
            Err(TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(30)),
        }
    }
}

fn remember(list: &mut Vec<String>, ids: impl IntoIterator<Item = String>) {
    let old = list.len().saturating_sub(50);
    list.drain(..old);
    list.extend(ids);
}

/// A request nobody at the laptop is known to have made.
struct Question {
    /// The requests a yes would cover.
    ids: Vec<String>,
    card: Card,
}

fn question(uid: u32, asked: &[(String, Option<String>, Vec<Process>)]) -> Question {
    let asker = asked.first().and_then(|(.., l)| l.first());
    let what = |(_, message, line): &(String, Option<String>, Vec<Process>)| {
        let command = line.first().map(hand::command);
        [message.as_ref().map(|m| hand::plain(m, 1000)), command].into_iter().flatten().collect::<Vec<_>>().join("\n")
    };
    let mut who: Vec<String> = asked.iter().map(|(.., l)| hand::who(l)).collect();
    who.dedup();
    if who.is_empty() {
        who.push("An app".into());
    }
    Question {
        ids: asked.iter().map(|(id, ..)| id.clone()).collect(),
        card: Card {
            uid,
            who: who.join(" and "),
            what: asked.iter().map(what).collect::<Vec<_>>().join("\n\n"),
            why: asker.and_then(|p| hand::reason(p.pid)),
            folder: asker.and_then(|p| hand::folder(p.pid)),
            seconds: ask::PATIENCE.as_secs(),
        },
    }
}

impl State {
    /// None if the person at the laptop asked for this themselves.
    fn question(&self, service: &str, pid: i32, uid: u32) -> Option<Question> {
        if service != "polkit-1" {
            let line = hand::line(pid);
            let id = line.first().map_or("unknown".into(), |p| format!("{} {:?}", p.pid, p.started));
            // sudo asks again after a wrong password, but the key was pressed only once.
            let mut typed = self.typed.lock().unwrap_or_else(|p| p.into_inner());
            if typed.contains(&id) {
                return None;
            }
            if hand::by_hand(&line, keys::now(), &self.presses) {
                remember(&mut typed, [id]);
                return None;
            }
            return Some(question(uid, &[(id, None, line)]));
        }
        // Polkit's message to the desktop came before this request, but it may still be on its way here.
        let end = Instant::now() + Duration::from_millis(300);
        let open = loop {
            let open = self.requests.open();
            if !open.is_empty() || Instant::now() > end {
                break open;
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        // Nothing says which of several dialogs this is. So all have to be by hand, and the window
        // shows every one that is not.
        let programs: Vec<_> = open
            .iter()
            .filter(|r| !r.by_hand)
            .map(|r| (r.id.clone(), Some(r.message.clone()), r.line.clone()))
            .collect();
        if !open.is_empty() && programs.is_empty() {
            return None;
        }
        let mut q = question(uid, &programs);
        if q.ids.is_empty() {
            q.ids.push("unknown dialog".into());
        }
        Some(q)
    }

    fn settled(&self) -> MutexGuard<'_, Vec<String>> {
        self.settled.lock().unwrap_or_else(|p| p.into_inner())
    }
}

#[allow(clippy::too_many_arguments)]
fn check(
    state: &State,
    s: &mut UnixStream,
    from: &Peer,
    rest: &[&str],
    logins: &[sys::Login],
    service: &str,
    user: &str,
    uid: u32,
) -> Result<(), Refusal> {
    let purpose = purpose(service).ok_or(Refusal::Disabled)?;
    let config = store::config();
    if (from.uid != 0 && from.uid != uid) || !allowed(purpose, &config) {
        return Err(Refusal::Disabled);
    }
    let asker = origin(from, rest).ok_or(Refusal::Remote)?;
    let cgroup = sys::cgroup(asker.pid).map_err(|_| Refusal::Remote)?;
    let trusted = match purpose {
        // Whoever asked gets the rights, so it has to be the person whose face is checked.
        Purpose::Admin => asker.uid == uid && sys::sits_here(uid, &cgroup, logins),
        Purpose::Login => !sys::in_remote_session(&cgroup, logins),
    };
    if !trusted {
        eprintln!("{service}: refused to check {user} for uid {} in {}", asker.uid, cgroup.trim());
        return Err(Refusal::Remote);
    }
    let faces = match store::faces(uid, user) {
        Ok(Some(f)) => f,
        Ok(None) => return Err(Refusal::NotEnrolled),
        Err(e) => {
            eprintln!("faces of {user}: {e:#}");
            return Err(Refusal::Broken);
        }
    };
    if misses(uid) >= MAX_MISMATCHES {
        return Err(Refusal::Locked);
    }
    let watch = s.try_clone().map_err(|_| Refusal::Broken)?;
    let gone = || hung_up(&watch);
    let question = match purpose {
        Purpose::Admin => state.question(service, asker.pid, uid),
        Purpose::Login => None,
    };
    let Some(q) = question else { return scan(state, s, &faces, service, user, uid, &gone) };

    if q.ids.iter().all(|id| state.settled().contains(id)) {
        return Err(Refusal::Disabled);
    }
    let refuse = |r: Refusal| {
        eprintln!("{service}: {user} not recognised: {}, asked by {}", r.code(), q.card.who);
        remember(&mut state.settled(), q.ids.iter().cloned());
        Err(r)
    };
    if !config.programs {
        return refuse(Refusal::Programs);
    }
    let _ = s.write_all(b"ASK\n");
    let Some(_turn) = take(&state.window, ask::PATIENCE, &gone) else { return refuse(Refusal::NoAnswer) };
    let mut window = match Window::open(&q.card) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("window: {e:#}");
            return refuse(Refusal::NoWindow);
        }
    };
    loop {
        if let Err(r) = window.wait(&state.presses, &gone) {
            return refuse(r);
        }
        window.say("look", "Look at the camera");
        let result = scan(state, s, &faces, service, user, uid, &|| gone() || window.closed());
        match result {
            Ok(()) => {
                eprintln!("{service}: {user} agreed to what {} asked for", q.card.who);
                state.requests.done(&q.ids);
                window.say("done", "Approved");
                return Ok(());
            }
            Err(Refusal::Cancelled) if !gone() => return refuse(Refusal::Declined),
            // Agents cannot type a password instead, so a bad scan gets another chance.
            Err(Refusal::Mismatch) if misses(uid) < MAX_MISMATCHES => window.say("again", "Face not recognised"),
            Err(Refusal::NoFace) => window.say("again", "No face in view"),
            Err(Refusal::NoLight) => window.say("again", "The infrared light did not come on"),
            Err(Refusal::CameraBusy) => window.say("again", "The infrared camera is in use"),
            Err(r) => return refuse(r),
        }
    }
}

/// One look through the camera.
fn scan(
    state: &State,
    s: &mut UnixStream,
    faces: &store::Faces,
    service: &str,
    user: &str,
    uid: u32,
    gone: &dyn Fn() -> bool,
) -> Result<(), Refusal> {
    let _guard = take(&state.camera, SOON, gone).ok_or(Refusal::CameraBusy)?;
    let _ = s.write_all(b"WAIT\n");
    match recognise(|| state.vision(), faces, gone) {
        Ok(m) => {
            set_misses(uid, 0);
            eprintln!("{service}: recognised {user}, score {:.2}, {} ms", m.score, m.took.as_millis());
            Ok(())
        }
        Err(r) => {
            if r == Refusal::Mismatch {
                set_misses(uid, misses(uid) + 1);
            }
            eprintln!("{service}: {user} not recognised: {}", r.code());
            Err(r)
        }
    }
}

/// Follows password changes, so the keyring keeps opening after `passwd`.
fn learn(uid: u32, user: &str, hexed: Option<&str>) -> Result<()> {
    let Some(new) = hexed.and_then(unhex).filter(|p| !p.is_empty()).map(vault::Secret::new) else { return Ok(()) };
    if !vault::exists(uid, user) {
        return Ok(());
    }
    if vault::open(uid, user).ok().flatten().is_some_and(|old| old.bytes() == new.bytes()) {
        return Ok(());
    }
    vault::seal(uid, user, &new)?;
    eprintln!("stored the new login password of {user} for the keyring");
    Ok(())
}

fn listener() -> Result<UnixListener> {
    let ours = std::env::var("LISTEN_PID").ok().and_then(|p| p.parse().ok()) == Some(std::process::id());
    if ours && std::env::var("LISTEN_FDS").as_deref() == Ok("1") {
        // SAFETY: systemd hands over exactly one socket as descriptor 3.
        return Ok(unsafe { UnixListener::from_raw_fd(3) });
    }
    fs::create_dir_all(RUN)?;
    let _ = fs::remove_file(SOCKET);
    let l = UnixListener::bind(SOCKET)?;
    fs::set_permissions(SOCKET, fs::Permissions::from_mode(0o666))?;
    Ok(l)
}

/// Only somebody who was watching before a request can say whether a key was pressed for it. So
/// while a face may give administrator rights, the service stays.
fn stays() -> bool {
    store::config().admin && pam::enabled()
}

pub fn run() -> Result<()> {
    let l = listener()?;
    l.set_nonblocking(true)?;
    let state = Arc::new(State::default());
    let mut idle = Instant::now();
    let mut watching = false;
    loop {
        if !watching && stays() {
            watching = true;
            keys::watch(state.presses.clone());
            polkit::watch(state.requests.clone(), state.presses.clone());
        }
        let loaded = state.vision.lock().unwrap_or_else(|p| p.into_inner()).is_some();
        let mut p = libc::pollfd { fd: l.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        // SAFETY: one valid pollfd.
        unsafe { libc::poll(&mut p, 1, if watching && !loaded { 60_000 } else { 5000 }) };
        if state.active.load(Ordering::SeqCst) > 0 {
            idle = Instant::now();
        }
        match l.accept() {
            Ok((s, _)) => {
                idle = Instant::now();
                s.set_nonblocking(false)?;
                let Ok(from) = peer(&s) else { continue };
                let plain = (from.uid != 0) as usize;
                if state.plain.fetch_add(plain, Ordering::SeqCst) + plain > MAX_OPEN {
                    state.plain.fetch_sub(plain, Ordering::SeqCst);
                    continue;
                }
                state.active.fetch_add(1, Ordering::SeqCst);
                let state = state.clone();
                std::thread::spawn(move || {
                    struct Done(Arc<State>, usize);
                    impl Drop for Done {
                        fn drop(&mut self) {
                            self.0.active.fetch_sub(1, Ordering::SeqCst);
                            self.0.plain.fetch_sub(self.1, Ordering::SeqCst);
                        }
                    }
                    let done = Done(state, plain);
                    if let Err(e) = handle(&done.0, from, s) {
                        eprintln!("request failed: {e:#}");
                    }
                });
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if idle.elapsed() > IDLE {
                    let stay = stays();
                    if stay && !loaded {
                        idle = Instant::now();
                        continue;
                    }
                    state.requests.stop();
                    if stay {
                        // Starts over as a small process. It keeps its number, so systemd's socket stays valid.
                        let e = std::process::Command::new("/usr/bin/sapa").arg("daemon").exec();
                        eprintln!("restart: {e}");
                    }
                    return Ok(());
                }
            }
            Err(e) => eprintln!("accept: {e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_requests() {
        assert_eq!(parse("AUTH\tsudo\tbudi\t1000\t0\n"), Some(("AUTH", "sudo", "budi", vec!["1000", "0"])));
        assert_eq!(parse("PASS\tlogin\tbudi\t6869\n"), Some(("PASS", "login", "budi", vec!["6869"])));
        for bad in ["", "AUTH\tsudo\n", "AUTH\tsudo\t\n", "A\tb\tc\td\te\tf\n"] {
            assert_eq!(parse(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn only_root_may_say_who_asked() {
        let who = |uid, rest: &[&str]| origin(&Peer { pid: 50, uid }, rest).map(|p| (p.uid, p.pid));
        assert_eq!(who(0, &["1000", "0"]), Some((1000, 50)));
        assert_eq!(who(0, &["1001", "77"]), Some((1001, 77)));
        assert_eq!(who(1001, &["1000", "77"]), Some((1001, 50)));
        // A module that does not say, or says nonsense, gets no face check.
        for rest in [&[][..], &["1000"], &["1000", "-1"], &["x", "0"], &["-1", "0"]] {
            assert_eq!(who(0, rest), None, "{rest:?}");
        }
    }

    #[test]
    fn waits_for_a_scan_that_is_ending() {
        let m = Mutex::new(());
        std::thread::scope(|s| {
            let g = m.lock().unwrap();
            assert!(take(&m, SOON, &|| true).is_none());
            let t = s.spawn(|| take(&m, SOON, &|| false).is_some());
            std::thread::sleep(Duration::from_millis(100));
            drop(g);
            assert!(t.join().unwrap());
        });
    }

    #[test]
    fn hex_round_trip() {
        assert_eq!(unhex(&hex(b"p\xc3\xa4ss\n")).unwrap(), b"p\xc3\xa4ss\n");
        assert!(unhex("abc").is_none() && unhex("zz").is_none() && unhex("é1").is_none());
    }
}
