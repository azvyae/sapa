//! Judges from pictures whether the infrared light is really on.
//!
//! Reading the control back is not proof: the test laptop reports "off" while
//! its emitter is still blinking. Brightness does not lie.

use crate::camera::Pattern;
use crate::v4l2::Gray;
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    /// `None` when the pictures stay dark.
    pub pattern: Option<Pattern>,
    pub lit: f32,
    pub dark: f32,
}

/// Pictures brighter than this on average count as lit when nothing alternates.
const STEADY_MIN: f32 = 15.0;

fn contrast(a: f32, b: f32) -> bool {
    let (hi, lo) = (a.max(b), a.min(b));
    hi - lo > 3.0 && hi > lo * 1.4 + 1.0
}

/// Classifies a run of frame brightness values.
pub fn classify(means: &[f32]) -> Light {
    if means.len() < 4 {
        return Light { pattern: None, lit: 0.0, dark: 0.0 };
    }
    let mut sorted = means.to_vec();
    sorted.sort_by(f32::total_cmp);
    let half = sorted.len() / 2;
    let avg = |s: &[f32]| s.iter().sum::<f32>() / s.len().max(1) as f32;
    let (dark, lit) = (avg(&sorted[..half]), avg(&sorted[half..]));
    let flips = means.windows(2).filter(|w| contrast(w[0], w[1])).count();
    let pattern = if flips * 10 >= (means.len() - 1) * 6 {
        Some(Pattern::Alternating)
    } else if avg(means) >= STEADY_MIN {
        Some(Pattern::Steady)
    } else {
        None
    };
    Light { pattern, lit, dark }
}

/// Sorts live frames into lit and dark ones and keeps the latest dark one.
pub struct Gate {
    pattern: Pattern,
    recent: VecDeque<f32>,
    previous: Option<Gray>,
    pub dark: Option<Gray>,
}

impl Gate {
    pub fn new(pattern: Pattern) -> Self {
        Self { pattern, recent: VecDeque::new(), previous: None, dark: None }
    }

    /// Returns the frame if it is worth looking for a face in.
    pub fn pass(&mut self, g: Gray) -> Option<Gray> {
        if self.pattern == Pattern::Steady {
            return Some(g);
        }
        let mean = g.mean();
        self.recent.push_back(mean);
        if self.recent.len() > 4 {
            self.recent.pop_front();
        }
        let peak = self.recent.iter().copied().fold(0.0, f32::max);
        if mean < peak * 0.7 {
            self.dark = Some(g);
            return None;
        }
        // While exposure ramps up, a dark frame shows only in hindsight.
        if let Some(p) = self.previous.replace(g.clone()).filter(|p| p.mean() < mean * 0.7) {
            self.dark = Some(p);
        }
        self.dark.is_some().then_some(g)
    }

    /// Whether lit and dark frames were seen taking turns just now.
    pub fn alternating(&self) -> bool {
        self.recent.iter().zip(self.recent.iter().skip(1)).any(|(a, b)| contrast(*a, *b))
    }

    /// True if the area got its brightness from our light. Screens glow without it and stay equal.
    pub fn lit_by_us(&self, lit: &Gray, area: (f32, f32, f32, f32)) -> bool {
        if self.pattern == Pattern::Steady {
            return true;
        }
        let Some(dark) = &self.dark else { return false };
        let (x, y, w, h) = area;
        let (on, off) = (lit.mean_in(x, y, w, h), dark.mean_in(x, y, w, h));
        on - off >= (on * 0.12).max(6.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Recorded on a Yoga Pro 7 14IRH8 (174f:181d).
    const ON: [f32; 24] = [
        1.6, 10.1, 1.6, 13.8, 2.0, 18.6, 2.5, 19.6, 2.8, 20.3, 3.0, 21.0, 3.3, 22.0, 3.5, 22.0, 3.7, 21.7, 3.7, 22.0,
        3.8, 22.2, 3.9, 22.4,
    ];
    const OFF: [f32; 20] =
        [1.9, 1.9, 0.7, 0.9, 1.8, 1.8, 1.0, 1.3, 1.9, 1.9, 1.4, 1.6, 2.0, 2.1, 1.8, 2.0, 2.2, 2.4, 2.2, 2.4];

    fn flat(v: u8) -> Gray {
        Gray { w: 8, h: 8, px: vec![v; 64] }
    }

    #[test]
    fn recognises_recorded_frames() {
        let l = classify(&ON);
        assert_eq!(l.pattern, Some(Pattern::Alternating));
        assert!(l.lit > 15.0 && l.dark < 5.0);
        assert_eq!(classify(&OFF).pattern, None);
        assert_eq!(classify(&[58.0; 12]).pattern, Some(Pattern::Steady));
        assert_eq!(classify(&[]).pattern, None);
    }

    #[test]
    fn notices_a_light_that_fades_after_a_few_frames() {
        // IdeaPad Pro 5 16IPH11 lights about eight frames when its colour camera is idle.
        let mut m = ON[..8].to_vec();
        m.extend([1.0; 16]);
        assert_eq!(classify(&m[m.len() - 12..]).pattern, None);
    }

    #[test]
    fn gate_passes_only_lit_frames() {
        let mut g = Gate::new(Pattern::Alternating);
        let seen: Vec<bool> = [3, 22, 3, 23, 4, 24].map(|v| g.pass(flat(v)).is_some()).to_vec();
        assert_eq!(seen, [false, true, false, true, false, true]);
        assert!(g.alternating());
    }

    #[test]
    fn a_glowing_screen_is_not_lit_by_us() {
        let mut g = Gate::new(Pattern::Alternating);
        g.dark = Some(flat(90));
        assert!(!g.lit_by_us(&flat(92), (0.0, 0.0, 8.0, 8.0)));
        g.dark = Some(flat(4));
        assert!(g.lit_by_us(&flat(92), (0.0, 0.0, 8.0, 8.0)));
    }
}
