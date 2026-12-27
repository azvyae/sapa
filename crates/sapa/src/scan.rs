//! First-time setup: finds the infrared camera and what makes its light work.
//!
//! Only the documented Windows Hello control is written, and only with modes the
//! camera advertises. Every step is judged by the pictures that come back.

use crate::camera::{candidates, Candidate, Pattern, Profile, Session};
use crate::light::{classify, Light};
use crate::msxu::{Control, MODE_ALTERNATING, MODE_OFF, MODE_SUBTRACTED};
use crate::v4l2::{fourcc_name, Device, Gray};
use anyhow::{bail, Result};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Default)]
pub struct How {
    /// Also try plugged-in cameras on a laptop that has its own.
    pub external: bool,
    /// The user sees the light of a camera that has no control for it.
    pub self_lit: bool,
}

/// The picture is bright, but it cannot be told whether from the camera's light or the room.
#[derive(Debug)]
pub struct NeedsEyes;

impl std::fmt::Display for NeedsEyes {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(
            "This camera does not let Sapa control its light, and the picture may be bright only because of the room. \
             Search again in a dark room, or confirm that a small red light near the camera was on just now.",
        )
    }
}

impl std::error::Error for NeedsEyes {}

pub struct Found {
    pub profile: Profile,
    pub light: Light,
    /// Whether the control was used, or the camera lights up by itself.
    pub controlled: bool,
}

/// Exposure needs a moment, and cameras that need a companion go dark after about eight frames.
const FRAMES: usize = 40;
const WARM_UP: usize = 6;
const TAIL: usize = 14;

fn watch(s: &mut Session, stop: &dyn Fn() -> bool, show: &mut dyn FnMut(&Gray)) -> Result<Vec<f32>> {
    let end = Instant::now() + Duration::from_secs(4);
    let mut means = Vec::new();
    while means.len() < FRAMES && (Instant::now() < end || means.len() < WARM_UP + TAIL) {
        if stop() {
            bail!("cancelled");
        }
        let g = s.frame()?;
        show(&g);
        means.push(g.mean());
    }
    Ok(means)
}

fn mode_name(m: u8) -> &'static str {
    match m {
        MODE_ALTERNATING => "blinking light",
        MODE_SUBTRACTED => "background subtraction",
        MODE_OFF => "general use",
        _ => "unknown mode",
    }
}

fn try_mode(
    c: &Candidate,
    mode: Option<u8>,
    companion: bool,
    stop: &dyn Fn() -> bool,
    show: &mut dyn FnMut(&Gray),
) -> Result<(Light, bool)> {
    let mut s = Session::start(c.node.clone(), c.fourcc, (c.width, c.height), mode, companion)?;
    let means = watch(&mut s, stop, show)?;
    let early = classify(&means[2.min(means.len())..(WARM_UP + 6).min(means.len())]);
    let tail = classify(&means[means.len().saturating_sub(TAIL)..]);
    // Lit at first and dark later: the light went out on its own.
    let faded = early.pattern.is_some() && tail.pattern.is_none();
    Ok((tail, faded))
}

/// Tries every infrared camera and returns the first whose light demonstrably works.
///
pub fn scan(
    how: How,
    log: &mut dyn FnMut(String),
    stop: &dyn Fn() -> bool,
    show: &mut dyn FnMut(&Gray),
) -> Result<Found> {
    let all = candidates(how.external);
    let mut bright = false;
    if all.is_empty() {
        bail!("No infrared camera found. Sapa needs a Windows Hello camera connected over USB.");
    }
    for c in &all {
        log(format!("Checking {}", c.describe()));
        let modes = match Device::open(&c.node.dev) {
            Ok(dev) => Control::find(&c.node, &dev).map(|k| k.modes()).unwrap_or_default(),
            Err(e) => {
                log(format!("Skipped: {e:#}"));
                continue;
            }
        };
        let profile = |mode, companion, pattern| Profile {
            name: c.node.name.clone(),
            vid: c.node.vid.clone(),
            pid: c.node.pid.clone(),
            serial: c.node.serial.clone(),
            port: c.node.port.clone(),
            place: c.node.place.clone(),
            fixed: c.node.fixed,
            interface: c.node.interface,
            index: c.node.index,
            format: fourcc_name(c.fourcc),
            width: c.width,
            height: c.height,
            mode,
            companion,
            pattern,
        };
        // The blinking and subtracting modes prove themselves; plain modes need a dark comparison.
        let (hello, plain): (Vec<u8>, Vec<u8>) = modes.iter().partition(|m| **m != MODE_OFF);
        for companion in [false, true] {
            let mut faded_any = false;
            for &m in &hello {
                let how = if companion { " with the colour camera running" } else { "" };
                match try_mode(c, Some(m), companion, stop, show) {
                    Ok((light, faded)) => {
                        faded_any |= faded;
                        if let Some(p) = light.pattern {
                            // A light that should blink but looks steady is daylight. Saving that would
                            // switch the check against screens off for good.
                            if m == MODE_ALTERNATING && p != Pattern::Alternating {
                                bright = true;
                                log(format!("{}{how}: too bright here to see it", mode_name(m)));
                                continue;
                            }
                            log(format!(
                                "{}{how}: light on, {:.0} lit against {:.0} dark",
                                mode_name(m),
                                light.lit,
                                light.dark
                            ));
                            return Ok(Found { profile: profile(Some(m), companion, p), light, controlled: true });
                        }
                        log(format!("{}{how}: stays dark", mode_name(m)));
                    }
                    Err(e) if stop() => return Err(e),
                    Err(e) => log(format!("{}{how}: {e:#}", mode_name(m))),
                }
            }
            if !companion && !hello.is_empty() && !faded_any {
                log("Trying again with the colour camera running".into());
            }
        }
        if bright {
            bail!("It is too bright to see the infrared light. Close the curtains or move out of the sun, then search again.");
        }
        let base = match try_mode(c, None, false, stop, show) {
            Ok((l, _)) => l,
            Err(e) if stop() => return Err(e),
            Err(e) => {
                log(format!("no pictures: {e:#}"));
                continue;
            }
        };
        if base.pattern == Some(Pattern::Steady) && !how.self_lit {
            return Err(NeedsEyes.into());
        }
        if let Some(p) = base.pattern {
            log(format!("The light comes on by itself, brightness {:.0}", base.lit));
            return Ok(Found { profile: profile(None, false, p), light: base, controlled: false });
        }
        for &m in &plain {
            if let Ok((light, _)) = try_mode(c, Some(m), false, stop, show) {
                if light.pattern.is_some() && light.lit > base.lit * 1.5 + 5.0 {
                    let p = light.pattern.unwrap_or(Pattern::Steady);
                    log(format!("{}: light on, brightness {:.0}", mode_name(m), light.lit));
                    return Ok(Found { profile: profile(Some(m), false, p), light, controlled: true });
                }
            }
        }
        if modes.is_empty() {
            log("This camera has no Windows Hello control and stays dark.".into());
        }
    }
    bail!(
        "An infrared camera is present, but its light stays off. Please open an issue with the output of: sapa report"
    )
}

/// A description for bug reports. Reads descriptors and formats, writes nothing.
pub fn report() -> String {
    let read =
        |f: &str| std::fs::read_to_string(format!("/sys/class/dmi/id/{f}")).unwrap_or_default().trim().to_string();
    let mut out = format!(
        "Sapa {}\nLaptop: {} {} ({})\nKernel: {}\n",
        env!("CARGO_PKG_VERSION"),
        read("sys_vendor"),
        read("product_version"),
        read("product_name"),
        std::fs::read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default().trim()
    );
    for n in crate::usb::nodes() {
        out += &format!("\n{} {}:{} interface {} index {}\n", n.name, n.vid, n.pid, n.interface, n.index);
        let Ok(dev) = Device::open(&n.dev) else {
            out += "  cannot open\n";
            continue;
        };
        if !dev.can_capture() {
            out += "  metadata only\n";
            continue;
        }
        for f in dev.formats() {
            out += &format!("  format {} {:?}\n", fourcc_name(f.fourcc), f.sizes);
        }
        for u in &n.units {
            let hello = if u.guid == crate::msxu::MSXU_GUID { " (Microsoft)" } else { "" };
            let guid = crate::usb::guid_text(&u.guid);
            out += &format!("  extension unit {} {guid}{hello} selectors {:?}\n", u.unit, u.selectors);
        }
        if let Some(c) = Control::find(&n, &dev) {
            out +=
                &format!("  Windows Hello control: {:?}, now {:?}\n", c.entries, c.current(&dev).unwrap_or_default());
        }
    }
    out
}
