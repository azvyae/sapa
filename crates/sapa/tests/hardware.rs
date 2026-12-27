//! Needs a Windows Hello camera and a person in front of it:
//! `cargo test --test hardware -- --ignored --nocapture`
//! Faces stay in memory; nothing is written to disk.

use sapa::camera::Session;
use sapa::light::Gate;
use sapa::scan::{scan, How};
use sapa::vision::{similarity, Vision};
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[test]
#[ignore = "needs an infrared camera and a person"]
fn finds_the_light_and_recognises_who_sits_there() {
    let found = scan(How::default(), &mut |m| println!("{m}"), &|| false, &mut |_| {}).unwrap();
    println!("{:#?}\n{:?}", found.profile, found.light);

    let v = Vision::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models")).unwrap();
    let mut known: Vec<Vec<f32>> = Vec::new();
    // Closing the camera between rounds makes it forget the light, as a reboot does.
    for round in 0..4 {
        let start = Instant::now();
        let mut last = start;
        let mut s = Session::open(&found.profile, Duration::from_secs(2)).unwrap();
        let mut gate = Gate::new(found.profile.pattern);
        let (mut scores, mut hits) = (Vec::new(), 0);
        while if round == 0 { known.len() < 14 } else { hits < 2 } {
            assert!(start.elapsed() < Duration::from_secs(10), "round {round}: no match, scores {scores:.2?}");
            let Some(g) = gate.pass(s.frame().unwrap()) else { continue };
            let faces = v.detect(&g).unwrap();
            let Some(f) = faces.first() else { continue };
            assert!(gate.lit_by_us(&g, (f.x, f.y, f.w, f.h)));
            let e = v.embed(&g, f).unwrap();
            if round > 0 {
                scores.push(known.iter().map(|k| similarity(k, &e)).fold(-1.0, f32::max));
                hits = if scores[scores.len() - 1] >= 0.58 { hits + 1 } else { 0 };
            } else if start.elapsed() > Duration::from_millis(1200) && last.elapsed() > Duration::from_millis(250) {
                // Like enrolment: settled exposure, samples spread over a few seconds.
                known.push(e);
                last = Instant::now();
            }
        }
        if round > 0 {
            println!("round {round}: recognised after {} ms, scores {scores:.2?}", start.elapsed().as_millis());
        }
        drop(s);
        std::thread::sleep(Duration::from_secs(2));
    }
}
