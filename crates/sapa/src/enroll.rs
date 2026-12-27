//! Learns a face: a few angles, checked for quality and for being one person.

use crate::camera::{Profile, Session};
use crate::light::Gate;
use crate::store::Look;
use crate::v4l2::Gray;
use crate::vision::{similarity, Embedding, Face, Vision};
use anyhow::{bail, Result};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// The poses asked for, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Straight,
    OneSide,
    OtherSide,
    Closer,
}

impl Step {
    pub const ALL: [Step; 4] = [Step::Straight, Step::OneSide, Step::OtherSide, Step::Closer];

    pub fn text(self) -> &'static str {
        match self {
            Step::Straight => "Look straight at the camera",
            Step::OneSide => "Turn your head slightly to one side",
            Step::OtherSide => "Now slightly to the other side",
            Step::Closer => "Look straight again and move a little closer or further away",
        }
    }

    fn samples(self) -> usize {
        match self {
            Step::Straight => 5,
            _ => 3,
        }
    }
}

pub enum Event<'a> {
    Frame(&'a Gray, Option<&'a Face>),
    Progress { step: Step, done: usize, total: usize, hint: Option<&'static str> },
}

/// Narrower than this and the recogniser has too few pixels.
const MIN_WIDTH: f32 = 50.0;
/// How far the nose has to move against the straight look to count as turned.
const TURN: f32 = 0.10;
/// The camera needs this long to settle its exposure.
const SETTLE: Duration = Duration::from_millis(1200);
/// Samples of one person under one light stay well above this.
const SAME_PERSON: f32 = 0.55;

pub fn enroll(
    vision: &Vision,
    profile: &Profile,
    label: &str,
    stop: &dyn Fn() -> bool,
    show: &mut dyn FnMut(Event),
) -> Result<Look> {
    let mut session = Session::open(profile, Duration::from_secs(2))?;
    let mut gate = Gate::new(profile.pattern);
    let total: usize = Step::ALL.iter().map(|s| s.samples()).sum();
    let mut samples: Vec<Embedding> = Vec::new();
    let opened = Instant::now();
    let (mut neutral_turn, mut neutral_width, mut side) = (0.0f32, 0.0f32, 0.0f32);

    for step in Step::ALL {
        let mut taken = 0;
        let started = Instant::now();
        let mut last = Instant::now() - Duration::from_secs(1);
        show(Event::Progress { step, done: samples.len(), total, hint: None });
        while taken < step.samples() {
            if stop() {
                bail!("cancelled");
            }
            if started.elapsed() > Duration::from_secs(40) {
                bail!("No clear picture for 40 seconds. Sit about an arm's length away, without strong sun behind you, and try again.");
            }
            let Some(frame) = gate.pass(session.frame()?) else { continue };
            if opened.elapsed() < SETTLE {
                show(Event::Frame(&frame, None));
                continue;
            }
            let faces = vision.detect(&frame)?;
            let face = faces.first().filter(|f| f.score > 0.75);
            show(Event::Frame(&frame, face));
            let mut say = |hint| show(Event::Progress { step, done: samples.len(), total, hint: Some(hint) });
            let Some(face) = face else {
                say("No face in the picture");
                continue;
            };
            if faces.len() > 1 && faces[1].w > face.w * 0.6 {
                say("Only one person at a time, please");
                continue;
            }
            if face.w < MIN_WIDTH {
                say("Come a little closer");
                continue;
            }
            if !gate.lit_by_us(&frame, (face.x, face.y, face.w, face.h)) {
                say("Too much light behind or on you");
                continue;
            }
            let turn = face.turn() - neutral_turn;
            let posed = match step {
                Step::Straight => face.turn().abs() < 0.25,
                Step::OneSide => turn.abs() > TURN,
                Step::OtherSide => turn.abs() > TURN && turn.signum() != side.signum(),
                Step::Closer => turn.abs() < TURN && (face.w / neutral_width - 1.0).abs() > 0.08,
            };
            // Leave a gap so samples differ instead of repeating one moment.
            if !posed || last.elapsed() < Duration::from_millis(250) {
                continue;
            }
            let e = vision.embed(&frame, face)?;
            if !samples.is_empty() && samples.iter().map(|s| similarity(s, &e)).fold(-1.0, f32::max) < SAME_PERSON {
                say("Hold still for a moment");
                continue;
            }
            let n = taken as f32;
            match step {
                Step::Straight => {
                    neutral_turn = (neutral_turn * n + face.turn()) / (n + 1.0);
                    neutral_width = (neutral_width * n + face.w) / (n + 1.0);
                }
                Step::OneSide => side = turn,
                _ => {}
            }
            samples.push(e);
            taken += 1;
            last = Instant::now();
            show(Event::Progress { step, done: samples.len(), total, hint: None });
        }
    }
    let created = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    Ok(Look { label: label.to_string(), created, samples })
}
