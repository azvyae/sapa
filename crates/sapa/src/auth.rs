//! One face check, from switching the camera on to a verdict.

use crate::camera::{Pattern, Session};
use crate::light::Gate;
use crate::store::{Config, Faces};
use crate::vision::Vision;
use crate::{store, sys};
use std::time::{Duration, Instant};

/// Why a face check ended without a match. The text form is part of the PAM protocol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    NotEnrolled,
    Disabled,
    Remote,
    /// A program asks, and programs may not.
    Programs,
    /// A program asks, and there is no screen to ask the person on.
    NoWindow,
    NoAnswer,
    Declined,
    LidClosed,
    Locked,
    CameraMissing,
    CameraBusy,
    NoLight,
    NoFace,
    Mismatch,
    Cancelled,
    Broken,
}

impl Refusal {
    pub fn code(self) -> &'static str {
        match self {
            Self::NotEnrolled => "not-enrolled",
            Self::Disabled => "disabled",
            Self::Remote => "remote",
            Self::Programs => "programs",
            Self::NoWindow => "no-window",
            Self::NoAnswer => "no-answer",
            Self::Declined => "declined",
            Self::LidClosed => "lid-closed",
            Self::Locked => "locked",
            Self::CameraMissing => "camera-missing",
            Self::CameraBusy => "camera-busy",
            Self::NoLight => "no-light",
            Self::NoFace => "no-face",
            Self::Mismatch => "mismatch",
            Self::Cancelled => "cancelled",
            Self::Broken => "broken",
        }
    }
}

/// What a yes means for a PAM service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// Opens the screen for the person in front of it.
    Login,
    /// Gives administrator rights to whoever asked.
    Admin,
}

/// Unlisted services never start the camera. `su` is missing on purpose: it checks
/// the target's face, not the caller's.
pub fn purpose(service: &str) -> Option<Purpose> {
    match service {
        "sudo" | "sudo-i" | "doas" | "polkit-1" => Some(Purpose::Admin),
        s => is_login(s).then_some(Purpose::Login),
    }
}

/// Whether the switch in the app that governs this purpose is on.
pub fn allowed(p: Purpose, c: &Config) -> bool {
    match p {
        Purpose::Login => c.login,
        Purpose::Admin => c.admin,
    }
}

/// Login managers and lock screens.
fn is_login(service: &str) -> bool {
    matches!(
        service,
        "gdm-password"
            | "gdm"
            | "lightdm"
            | "sddm"
            | "plasmalogin"
            | "greetd"
            | "ly"
            | "lxdm"
            | "login"
            | "cosmic-greeter"
            | "kde"
            | "kscreenlocker"
            | "gnome-screensaver"
            | "cinnamon-screensaver"
            | "mate-screensaver"
            | "xfce4-screensaver"
            | "xscreensaver"
            | "swaylock"
            | "hyprlock"
            | "i3lock"
            | "gtklock"
            | "waylock"
    )
}

/// Longest a scan may take, and how soon it gives up when nobody is there.
const TOTAL: Duration = Duration::from_millis(5000);
const EMPTY: Duration = Duration::from_millis(3000);
/// Matching frames needed in a row, so one odd frame cannot unlock.
const HITS: u32 = 2;

pub struct Match {
    pub score: f32,
    pub took: Duration,
}

/// Compares the person in front of the camera with the enrolled faces.
pub fn recognise(
    vision: impl FnOnce() -> anyhow::Result<std::sync::Arc<Vision>> + Send,
    faces: &Faces,
    cancelled: &dyn Fn() -> bool,
) -> Result<Match, Refusal> {
    let start = Instant::now();
    let profile = match store::camera() {
        Ok(Some(p)) => p,
        Ok(None) => return Err(Refusal::NotEnrolled),
        Err(e) => {
            eprintln!("camera settings: {e:#}");
            return Err(Refusal::Broken);
        }
    };
    if sys::camera_covered(profile.fixed) {
        return Err(Refusal::LidClosed);
    }
    let threshold = store::config().strictness.threshold();

    // The camera needs half a second to settle; load the models meanwhile.
    let (vision, session) = std::thread::scope(|s| {
        let v = s.spawn(vision);
        let session = Session::open(&profile, Duration::from_millis(1500));
        (v.join(), session)
    });
    let vision = match vision {
        Ok(Ok(v)) => v,
        Ok(Err(e)) => {
            eprintln!("models: {e:#}");
            return Err(Refusal::Broken);
        }
        Err(_) => return Err(Refusal::Broken),
    };
    let mut session = session.map_err(|e| {
        eprintln!("camera: {e:#}");
        let busy = e
            .chain()
            .any(|c| c.downcast_ref::<std::io::Error>().is_some_and(|e| e.raw_os_error() == Some(libc::EBUSY)));
        if busy {
            Refusal::CameraBusy
        } else {
            Refusal::CameraMissing
        }
    })?;

    let opened = Instant::now();
    let mut gate = Gate::new(profile.pattern);
    let (mut hits, mut seen, mut best, mut retried) = (0, false, -1.0f32, 0);
    loop {
        let t = opened.elapsed();
        if cancelled() {
            return Err(Refusal::Cancelled);
        }
        if t > TOTAL || (t > EMPTY && !seen) {
            eprintln!("no match after {} ms, best score {best:.2}", start.elapsed().as_millis());
            let dark = profile.pattern == Pattern::Alternating && !gate.alternating();
            return Err(if seen {
                Refusal::Mismatch
            } else if dark {
                Refusal::NoLight
            } else {
                Refusal::NoFace
            });
        }
        // The light can be lost to suspend or to another program: ask again, then try harder.
        if profile.pattern == Pattern::Alternating && !gate.alternating() {
            if retried == 0 && t > Duration::from_millis(700) {
                retried = 1;
                eprintln!("infrared light is off, switching it on again");
                session.relight();
            } else if retried == 1 && t > Duration::from_millis(1500) {
                retried = 2;
                let _ = session.start_companion();
                session.relight();
            }
        }
        let frame = match session.frame() {
            Ok(f) => f,
            Err(e) => {
                eprintln!("camera: {e:#}");
                return Err(Refusal::CameraMissing);
            }
        };
        let Some(frame) = gate.pass(frame) else { continue };
        let found = vision.detect(&frame).map_err(|e| {
            eprintln!("detector: {e:#}");
            Refusal::Broken
        })?;
        let mut hit = false;
        // Only the person in front counts, not the owner somewhere behind them.
        if let Some(f) = found.first().filter(|f| f.score > 0.7 && f.w >= 40.0) {
            seen = true;
            if gate.lit_by_us(&frame, (f.x, f.y, f.w, f.h)) {
                if let Ok(e) = vision.embed(&frame, f) {
                    let score = faces.best_match(&e);
                    best = best.max(score);
                    hit = score >= threshold;
                }
            }
        }
        if !found.is_empty() {
            hits = if hit { hits + 1 } else { 0 };
        }
        if hits >= HITS {
            return Ok(Match { score: best, took: start.elapsed() });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn services_are_sorted_by_what_a_yes_gives() {
        for s in ["sudo", "sudo-i", "polkit-1"] {
            assert_eq!(purpose(s), Some(Purpose::Admin), "{s}");
        }
        assert_eq!(purpose("gdm-password"), Some(Purpose::Login));
        // su would approve one account with another person's face. The rest have no business with a camera.
        for s in ["su", "su-l", "cups", "cron", "sshd", "chsh", "gdm-launch-environment", ""] {
            assert_eq!(purpose(s), None, "{s}");
        }
    }

    #[test]
    fn one_switch_covers_every_way_to_administrator_rights() {
        let c = Config { admin: false, ..Config::default() };
        assert!(!allowed(Purpose::Admin, &c) && allowed(Purpose::Login, &c));
    }
}
