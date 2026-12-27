//! The saved infrared camera and how it is found and switched on again.
//!
//! Cameras forget the emitter setting whenever they are closed or suspended, so
//! nothing here relies on state surviving: every session looks the camera up by
//! identity, writes the setting, and the caller checks real frames.

use crate::msxu::{Control, MODE_ALTERNATING, MODE_OFF, MODE_SUBTRACTED};
use crate::usb::{self, Node};
use crate::v4l2::{fourcc_name, Device, Format, FourCc, Gray, Stream, IR_FORMATS};
use anyhow::{anyhow, bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pattern {
    /// Lit and dark frames take turns.
    Alternating,
    /// The light stays on.
    Steady,
}

/// Everything needed to find the camera again. Never contains `/dev/videoN`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub vid: String,
    pub pid: String,
    pub serial: String,
    pub port: String,
    /// See `Node::place`. Empty in profiles from version 0.1.
    #[serde(default)]
    pub place: String,
    /// Built into the laptop. A camera in another port is then never accepted.
    #[serde(default)]
    pub fixed: bool,
    pub interface: u8,
    pub index: u32,
    pub format: String,
    pub width: u32,
    pub height: u32,
    /// Windows Hello mode to request; `None` for cameras that light up by themselves.
    pub mode: Option<u8>,
    /// Some cameras keep the light on only while their colour half streams too.
    pub companion: bool,
    pub pattern: Pattern,
}

impl Profile {
    pub fn fourcc(&self) -> FourCc {
        let mut f = *b"    ";
        for (d, s) in f.iter_mut().zip(self.format.bytes()) {
            *d = s;
        }
        f
    }

    /// Picks the saved camera from the current nodes. A different camera is never returned.
    ///
    /// USB IDs and serial numbers are whatever a device claims, so a gadget can copy them.
    /// Its port it cannot choose, and it cannot sit inside the case.
    pub fn resolve(&self, nodes: &[Node]) -> Option<Node> {
        let same = |n: &&Node| {
            n.vid == self.vid && n.pid == self.pid && n.interface == self.interface && n.index == self.index
        };
        nodes
            .iter()
            .filter(same)
            .find(|n| {
                !self.place.is_empty() && n.place == self.place && n.serial == self.serial && n.fixed >= self.fixed
            })
            .cloned()
    }

    /// Adds the place to a profile saved by version 0.1, which knew only the bus position. That
    /// position may have changed since, which is fine for a camera inside the case.
    pub fn migrate(&mut self, nodes: &[Node]) -> bool {
        // Bright sun could make 0.1 believe that a blinking light is steady, which turned the
        // check against screens off.
        if self.mode == Some(MODE_ALTERNATING) {
            self.pattern = Pattern::Alternating;
        }
        if !self.place.is_empty() {
            return true;
        }
        let old = |n: &&Node| {
            (n.port == self.port || n.fixed)
                && n.serial == self.serial
                && (&n.vid, &n.pid, n.interface, n.index) == (&self.vid, &self.pid, self.interface, self.index)
        };
        let Some(n) = nodes.iter().find(old) else { return false };
        (self.place, self.fixed) = (n.place.clone(), n.fixed);
        true
    }

    /// Whether a face on a screen can be told from a real one: with a blinking light by
    /// comparing frames, and in the subtracting mode by the camera itself.
    pub fn refuses_screens(&self) -> bool {
        self.pattern == Pattern::Alternating || self.mode == Some(MODE_SUBTRACTED)
    }
}

/// An infrared-capable node with the format to use.
#[derive(Clone, Debug)]
pub struct Candidate {
    pub node: Node,
    pub fourcc: FourCc,
    pub width: u32,
    pub height: u32,
    pub hello: bool,
}

/// Prefers the size closest to 640 wide: plenty for a face and quick to process.
fn best_size(sizes: &[(u32, u32)]) -> Option<(u32, u32)> {
    sizes.iter().copied().min_by_key(|(w, _)| w.abs_diff(640))
}

fn pick_format(formats: &[Format], hello: bool) -> Option<(FourCc, u32, u32)> {
    let native = formats.iter().find(|f| IR_FORMATS.contains(&f.fourcc));
    // Some infrared streams are labelled as colour; accept that only on a Windows Hello interface.
    let fallback = || formats.iter().find(|f| hello && [*b"YUYV", *b"NV12"].contains(&f.fourcc));
    let f = native.or_else(fallback)?;
    let (w, h) = best_size(&f.sizes)?;
    Some((f.fourcc, w, h))
}

/// Infrared cameras worth trying. A plugged-in camera is offered only when the laptop has
/// none of its own, or on request: it could be a gadget that plays a recording.
pub fn candidates(external: bool) -> Vec<Candidate> {
    let mut all = infrared();
    if !external && all.iter().any(|c| c.node.fixed) {
        all.retain(|c| c.node.fixed);
    }
    all
}

fn infrared() -> Vec<Candidate> {
    let mut out: Vec<Candidate> = usb::nodes()
        .into_iter()
        .filter_map(|node| {
            let dev = Device::open(&node.dev).ok()?;
            if !dev.can_capture() {
                return None;
            }
            let hello = Control::find(&node, &dev).is_some();
            let (fourcc, width, height) = pick_format(&dev.formats(), hello)?;
            Some(Candidate { node, fourcc, width, height, hello })
        })
        .collect();
    out.sort_by_key(|c| (!c.node.fixed, !c.hello, !IR_FORMATS.contains(&c.fourcc)));
    out
}

/// Keeps the colour half of the camera streaming and throws its frames away.
struct Companion {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Companion {
    fn start(ir: &Node) -> Result<Self> {
        for n in usb::nodes().into_iter().filter(|n| n.port == ir.port && n.dev != ir.dev) {
            let Ok(dev) = Device::open(&n.dev) else { continue };
            if !dev.can_capture() {
                continue;
            }
            let formats = dev.formats();
            let Some((fourcc, (w, h))) = formats
                .iter()
                .filter(|f| !IR_FORMATS.contains(&f.fourcc))
                .find_map(|f| Some((f.fourcc, *f.sizes.iter().min_by_key(|(w, h)| w * h)?)))
            else {
                continue;
            };
            let mut stream = dev.stream(fourcc, w, h).context("start the colour camera")?;
            let stop = Arc::new(AtomicBool::new(false));
            let flag = stop.clone();
            let thread = std::thread::spawn(move || {
                while !flag.load(Ordering::Relaxed) {
                    let _ = stream.frame(Duration::from_millis(200));
                }
            });
            return Ok(Self { stop, thread: Some(thread) });
        }
        bail!("no colour camera next to the infrared one")
    }
}

impl Drop for Companion {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// A running infrared stream with its light requested.
pub struct Session {
    stream: Stream,
    node: Node,
    control: Option<Control>,
    mode: Option<u8>,
    companion: Option<Companion>,
}

impl Session {
    pub fn start(node: Node, fourcc: FourCc, size: (u32, u32), mode: Option<u8>, companion: bool) -> Result<Self> {
        let dev = Device::open(&node.dev)?;
        let control = Control::find(&node, &dev);
        if let Some(m) = mode {
            // Looked up again each time, so a firmware update that moves the unit is harmless.
            control.as_ref().ok_or_else(|| anyhow!("the camera lost its Windows Hello control"))?.set(&dev, m)?;
        }
        let stream = dev.stream(fourcc, size.0, size.1)?;
        let mut s = Self { stream, node, control, mode, companion: None };
        if companion {
            s.start_companion()?;
        }
        Ok(s)
    }

    /// Opens the saved camera, waiting briefly for it to come back after resume.
    pub fn open(p: &Profile, patience: Duration) -> Result<Self> {
        let end = std::time::Instant::now() + patience;
        loop {
            let r = match p.resolve(&usb::nodes()) {
                Some(node) => Self::start(node, p.fourcc(), (p.width, p.height), p.mode, p.companion),
                None => Err(anyhow!("infrared camera {}:{} is not connected", p.vid, p.pid)),
            };
            match r {
                Err(_) if std::time::Instant::now() < end => std::thread::sleep(Duration::from_millis(100)),
                r => return r,
            }
        }
    }

    pub fn frame(&mut self) -> Result<Gray> {
        self.stream.frame(Duration::from_millis(1500))
    }

    /// Requests the light once more.
    pub fn relight(&self) {
        if let (Some(c), Some(m)) = (&self.control, self.mode) {
            let _ = c.set(&self.stream.dev, m);
        }
    }

    pub fn start_companion(&mut self) -> Result<()> {
        if self.companion.is_none() {
            self.companion = Some(Companion::start(&self.node)?);
        }
        Ok(())
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if let (Some(c), Some(_)) = (&self.control, self.mode) {
            let _ = c.set(&self.stream.dev, MODE_OFF);
        }
    }
}

impl Candidate {
    pub fn describe(&self) -> String {
        format!(
            "{} ({}:{}, interface {}, {} {}x{})",
            self.node.name,
            self.node.vid,
            self.node.pid,
            self.node.interface,
            fourcc_name(self.fourcc),
            self.width,
            self.height
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(vid: &str, interface: u8, index: u32, place: &str, dev: &str) -> Node {
        Node {
            dev: dev.into(),
            name: "cam".into(),
            vid: vid.into(),
            pid: "181d".into(),
            serial: "0001".into(),
            port: "3-6".into(),
            place: place.into(),
            fixed: place == INSIDE,
            interface,
            index,
            units: vec![],
        }
    }

    const INSIDE: &str = "0000:00:14.0/480/6";
    const OUTSIDE: &str = "0000:00:14.0/480/8.2";

    fn profile() -> Profile {
        Profile {
            name: "cam".into(),
            vid: "174f".into(),
            pid: "181d".into(),
            serial: "0001".into(),
            port: "3-6".into(),
            place: INSIDE.into(),
            fixed: true,
            interface: 2,
            index: 0,
            format: "GREY".into(),
            width: 640,
            height: 360,
            mode: Some(2),
            companion: false,
            pattern: Pattern::Alternating,
        }
    }

    #[test]
    fn finds_the_camera_after_video_numbers_moved() {
        // A webcam took video0 and video1, and the colour half shares the serial number.
        let nodes = [
            node("0bda", 0, 0, OUTSIDE, "/dev/video0"),
            node("174f", 0, 0, INSIDE, "/dev/video2"),
            node("174f", 2, 0, INSIDE, "/dev/video5"),
            node("174f", 2, 1, INSIDE, "/dev/video6"),
        ];
        assert_eq!(profile().resolve(&nodes).unwrap().dev.to_str(), Some("/dev/video5"));
    }

    #[test]
    fn never_accepts_a_copy_of_the_camera() {
        // Same IDs, serial number and layout, but plugged in from outside.
        assert!(profile().resolve(&[node("174f", 2, 0, OUTSIDE, "/dev/video0")]).is_none());
        // On the same port number, but not inside the case.
        let copy = Node { fixed: false, ..node("174f", 2, 0, INSIDE, "/dev/video0") };
        assert!(profile().resolve(&[copy]).is_none());
        let other = Node { serial: "0002".into(), ..node("174f", 2, 0, INSIDE, "/dev/video0") };
        assert!(profile().resolve(&[other]).is_none());
        assert!(profile().resolve(&[node("0bda", 2, 0, INSIDE, "/dev/video0")]).is_none());
    }

    #[test]
    fn takes_over_a_profile_from_version_0_1() {
        let mut old = serde_json::to_value(profile()).unwrap();
        old.as_object_mut().unwrap().retain(|k, _| k != "place" && k != "fixed");
        let mut p: Profile = serde_json::from_value(old).unwrap();
        let nodes = [node("174f", 2, 0, INSIDE, "/dev/video2")];
        assert!(p.resolve(&nodes).is_none());
        (p.pattern, p.port) = (Pattern::Steady, "1-6".into());
        assert!(p.migrate(&nodes) && p.migrate(&nodes));
        assert_eq!((p.place.as_str(), p.fixed, p.pattern), (INSIDE, true, Pattern::Alternating));
        // A plugged-in copy on another port is not taken over.
        let mut p = Profile { place: String::new(), port: "1-6".into(), ..profile() };
        assert!(!p.migrate(&[node("174f", 2, 0, OUTSIDE, "/dev/video2")]));
    }

    #[test]
    fn knows_which_cameras_can_refuse_screens() {
        let with = |mode, pattern| Profile { mode, pattern, ..profile() }.refuses_screens();
        assert!(with(Some(2), Pattern::Alternating) && with(Some(4), Pattern::Steady));
        assert!(!with(None, Pattern::Steady) && !with(Some(1), Pattern::Steady));
    }

    #[test]
    fn takes_colour_formats_only_on_hello_interfaces() {
        let yuyv = [Format { fourcc: *b"YUYV", sizes: vec![(640, 480), (1920, 1080)] }];
        assert_eq!(pick_format(&yuyv, false), None);
        assert_eq!(pick_format(&yuyv, true), Some((*b"YUYV", 640, 480)));
        let grey = [Format { fourcc: *b"GREY", sizes: vec![(340, 340), (640, 360)] }];
        assert_eq!(pick_format(&grey, false), Some((*b"GREY", 640, 360)));
    }
}
