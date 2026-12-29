//! When a real key, button or touchpad was last pressed.
//!
//! Read from the kernel, so a program that only pretends to click or type leaves no trace here.
//! The kernel is told to pass on Enter, the right arrow, clicks and touches and nothing else:
//! what somebody types never reaches this service.

use std::collections::{HashMap, VecDeque};
use std::ffi::CString;
use std::fs;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::fs::OpenOptionsExt;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Enter,
    /// A mouse button, or a short tap on a touchpad or touchscreen.
    Click,
    /// A finger was put down. It may only be moving the pointer.
    Touch,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Press {
    pub key: Key,
    /// Since boot, like the start time of a process.
    pub at: Duration,
}

/// The latest presses, oldest first.
#[derive(Default)]
pub struct Presses(Mutex<VecDeque<Press>>);

impl Presses {
    pub fn add(&self, key: Key, at: Duration) {
        let mut l = self.0.lock().unwrap_or_else(|p| p.into_inner());
        if l.len() == 32 {
            l.pop_front();
        }
        l.push_back(Press { key, at });
    }

    pub fn list(&self) -> Vec<Press> {
        self.0.lock().unwrap_or_else(|p| p.into_inner()).iter().copied().collect()
    }

    /// Uses a press up, so it cannot vouch for a second request. False if another one was faster.
    pub fn take(&self, press: Press) -> bool {
        let mut l = self.0.lock().unwrap_or_else(|p| p.into_inner());
        let found = l.iter().position(|p| *p == press);
        found.is_some_and(|i| l.remove(i).is_some())
    }
}

/// Time since boot, including sleep.
pub fn now() -> Duration {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: valid out-parameter.
    unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) };
    Duration::new(t.tv_sec as u64, t.tv_nsec as u32)
}

const EV_KEY: u16 = 1;
const ENTER: u16 = 28;
const KEYPAD_ENTER: u16 = 96;
const RIGHT: u16 = 106;
const LEFT_BUTTON: u16 = 0x110;
const TOUCH: u16 = 0x14a;

/// A finger that stays longer than this moves the pointer, it does not tap.
const TAP: Duration = Duration::from_millis(250);

/// `struct input_mask` of the kernel.
#[repr(C)]
struct Mask {
    kind: u32,
    size: u32,
    codes: u64,
}
const EVIOCSCLOCKID: libc::c_ulong = 0x4004_45a0;
const EVIOCSMASK: libc::c_ulong = 0x4010_4593;

/// Turns the events of one device into presses.
#[derive(Default)]
struct Reader {
    down: Option<Duration>,
}

impl Reader {
    fn event(&mut self, at: Duration, kind: u16, code: u16, value: i32, to: &Presses) {
        match (kind, code, value) {
            (EV_KEY, ENTER | KEYPAD_ENTER, 1) => to.add(Key::Enter, at),
            (EV_KEY, RIGHT, 1) => to.add(Key::Right, at),
            (EV_KEY, LEFT_BUTTON, 1) => to.add(Key::Click, at),
            (EV_KEY, TOUCH, 1) => {
                self.down = Some(at);
                to.add(Key::Touch, at);
            }
            (EV_KEY, TOUCH, 0) => {
                let down = self.down.take();
                if down.is_some_and(|d| at.saturating_sub(d) <= TAP) {
                    to.add(Key::Click, at);
                }
            }
            _ => {}
        }
    }

    fn read(&mut self, bytes: &[u8], to: &Presses) {
        const SIZE: usize = std::mem::size_of::<libc::input_event>();
        for b in bytes.chunks_exact(SIZE) {
            // SAFETY: input_event is plain data and `b` has exactly its size.
            let e = unsafe { std::ptr::read_unaligned(b.as_ptr() as *const libc::input_event) };
            let at = Duration::new(e.time.tv_sec as u64, e.time.tv_usec as u32 * 1000);
            self.event(at, e.type_, e.code, e.value, to);
        }
    }
}

/// Devices that programs make with uinput live here. Bluetooth ones do not.
fn made_by_a_program(name: &str) -> bool {
    match fs::canonicalize(format!("/sys/class/input/{name}")) {
        Ok(p) => p.starts_with("/sys/devices/virtual/input"),
        Err(_) => true,
    }
}

fn open(name: &str) -> io::Result<fs::File> {
    let f = fs::OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(format!("/dev/input/{name}"))?;
    // The kernel takes masks in steps of 8 bytes only.
    let mut keys = [0u8; 96];
    for k in [ENTER, KEYPAD_ENTER, RIGHT, LEFT_BUTTON, TOUCH] {
        keys[k as usize / 8] |= 1 << (k % 8);
    }
    // The mask of kind 0 says which kinds of events pass at all.
    let kinds = [1u8 << EV_KEY, 0, 0, 0, 0, 0, 0, 0];
    let clock: libc::c_int = libc::CLOCK_BOOTTIME;
    let check = |r: libc::c_int| if r == 0 { Ok(()) } else { Err(io::Error::last_os_error()) };
    // SAFETY: each argument has the layout its request asks for and outlives the call.
    unsafe {
        check(libc::ioctl(f.as_raw_fd(), EVIOCSCLOCKID as _, &clock))?;
        for (kind, codes) in [(0, &kinds[..]), (EV_KEY as u32, &keys[..])] {
            let m = Mask { kind, size: codes.len() as u32, codes: codes.as_ptr() as u64 };
            check(libc::ioctl(f.as_raw_fd(), EVIOCSMASK as _, &m))?;
        }
    }
    Ok(f)
}

/// Tells when something in a directory appears or changes its permissions.
fn watch_dir(dir: &str) -> io::Result<OwnedFd> {
    let path = CString::new(dir)?;
    // SAFETY: valid path; the descriptor is checked before it is owned.
    unsafe {
        let fd = libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK);
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        let fd = OwnedFd::from_raw_fd(fd);
        if libc::inotify_add_watch(fd.as_raw_fd(), path.as_ptr(), libc::IN_CREATE | libc::IN_ATTRIB) < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(fd)
    }
}

/// Follows every keyboard, mouse, touchpad and touchscreen until the service ends.
pub fn watch(presses: Arc<Presses>) {
    std::thread::spawn(move || {
        if let Err(e) = follow(&presses) {
            eprintln!("keyboard and mouse: {e}. Every request counts as one of a program.");
        }
    });
}

fn follow(presses: &Presses) -> io::Result<()> {
    let news = watch_dir("/dev/input")?;
    let mut devices: HashMap<String, (fs::File, Reader)> = HashMap::new();
    let mut look = true;
    let mut buf = [0u8; 24 * 64];
    loop {
        if look {
            for e in fs::read_dir("/dev/input")?.flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if !name.starts_with("event") || devices.contains_key(&name) || made_by_a_program(&name) {
                    continue;
                }
                match open(&name) {
                    Ok(f) => {
                        devices.insert(name, (f, Reader::default()));
                    }
                    Err(e) => eprintln!("{name}: {e}"),
                }
            }
        }
        let names: Vec<String> = devices.keys().cloned().collect();
        let fds = names.iter().map(|n| devices[n].0.as_raw_fd()).chain([news.as_raw_fd()]);
        let mut polls: Vec<_> = fds.map(|fd| libc::pollfd { fd, events: libc::POLLIN, revents: 0 }).collect();
        // SAFETY: `polls` is valid for its length.
        if unsafe { libc::poll(polls.as_mut_ptr(), polls.len() as _, -1) } < 0 {
            let e = io::Error::last_os_error();
            if e.kind() != io::ErrorKind::Interrupted {
                return Err(e);
            }
            look = false;
            continue;
        }
        look = polls[names.len()].revents != 0;
        if look {
            // SAFETY: valid buffer. What changed does not matter, the directory is read again.
            unsafe { libc::read(news.as_raw_fd(), buf.as_mut_ptr() as *mut _, buf.len()) };
        }
        for (name, p) in names.iter().zip(&polls).filter(|(_, p)| p.revents != 0) {
            // SAFETY: valid buffer.
            let n = unsafe { libc::read(p.fd, buf.as_mut_ptr() as *mut _, buf.len()) };
            if n > 0 {
                if let Some((_, r)) = devices.get_mut(name) {
                    r.read(&buf[..n as usize], presses);
                }
            } else if n == 0 || io::Error::last_os_error().kind() != io::ErrorKind::WouldBlock {
                // Unplugged.
                devices.remove(name);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn after(events: &[(u64, u16, i32)]) -> Vec<(Key, u64)> {
        let (p, mut r) = (Presses::default(), Reader::default());
        for (at, code, value) in events {
            r.event(ms(*at), EV_KEY, *code, *value, &p);
        }
        p.list().iter().map(|p| (p.key, p.at.as_millis() as u64)).collect()
    }

    #[test]
    fn a_held_key_counts_once() {
        assert_eq!(after(&[(10, ENTER, 1), (300, ENTER, 2), (330, ENTER, 2), (340, ENTER, 0)]), [(Key::Enter, 10)]);
        assert_eq!(after(&[(10, LEFT_BUTTON, 1), (90, LEFT_BUTTON, 0)]), [(Key::Click, 10)]);
    }

    #[test]
    fn a_tap_is_a_click_and_moving_the_pointer_is_not() {
        assert_eq!(after(&[(10, TOUCH, 1), (110, TOUCH, 0)]), [(Key::Touch, 10), (Key::Click, 110)]);
        assert_eq!(after(&[(10, TOUCH, 1), (900, TOUCH, 0)]), [(Key::Touch, 10)]);
    }

    #[test]
    fn reads_what_the_kernel_writes() {
        // SAFETY: plain data.
        let mut e: libc::input_event = unsafe { std::mem::zeroed() };
        e.time.tv_sec = 7;
        e.time.tv_usec = 500_000;
        (e.type_, e.code, e.value) = (EV_KEY, ENTER, 1);
        let size = std::mem::size_of_val(&e);
        // SAFETY: reads the bytes of `e`.
        let one = unsafe { std::slice::from_raw_parts(&e as *const _ as *const u8, size) };
        let p = Presses::default();
        Reader::default().read(&[one, one, &one[..5]].concat(), &p);
        assert_eq!(p.list(), [Press { key: Key::Enter, at: ms(7500) }; 2]);
    }

    #[test]
    fn keeps_only_the_latest() {
        let p = Presses::default();
        (0..100).for_each(|i| p.add(Key::Enter, ms(i)));
        assert_eq!((p.list().len(), p.list()[31].at), (32, ms(99)));
        let last = p.list()[31];
        assert!(p.take(last) && !p.take(last) && p.list().len() == 31);
    }

    #[test]
    fn the_clock_is_the_one_processes_are_measured_with() {
        let me = crate::hand::Process::read(std::process::id() as i32).unwrap();
        assert!(me.started <= now() && now() - me.started < Duration::from_secs(3600));
    }
}
