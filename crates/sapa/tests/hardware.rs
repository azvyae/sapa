//! Needs a Windows Hello camera and a person in front of it:
//! `cargo test --test hardware -- --ignored --nocapture`
//! Faces stay in memory; nothing is written to disk.

use sapa::camera::Session;
use sapa::light::Gate;
use sapa::scan::scan;
use sapa::vision::{similarity, Vision};
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[test]
#[ignore = "needs an infrared camera and a person"]
fn finds_the_light_and_recognises_who_sits_there() {
    let found = scan(&mut |m| println!("{m}"), &|| false, &mut |_| {}).unwrap();
    println!("{:#?}\n{:?}", found.profile, found.light);

    let v = Vision::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models")).unwrap();
    let mut known: Vec<Vec<f32>> = Vec::new();
    // Closing the camera between rounds makes it forget the light, as a reboot does.
    for round in 0..3 {
        let start = Instant::now();
        let mut s = Session::open(&found.profile, Duration::from_secs(2)).unwrap();
        let mut gate = Gate::new(found.profile.pattern);
        let mut scores = Vec::new();
        while scores.len() < 5 {
            assert!(start.elapsed() < Duration::from_secs(8), "no face within 8 seconds");
            let Some(g) = gate.pass(s.frame().unwrap()) else { continue };
            // Enrolment waits for the exposure to settle; later rounds match right away.
            if round == 0 && start.elapsed() < Duration::from_millis(1200) {
                continue;
            }
            let t = Instant::now();
            let faces = v.detect(&g).unwrap();
            let Some(f) = faces.first() else { continue };
            assert!(gate.lit_by_us(&g, (f.x, f.y, f.w, f.h)));
            let e = v.embed(&g, f).unwrap();
            if scores.is_empty() {
                println!(
                    "round {round}: first face after {} ms, {} ms per frame",
                    start.elapsed().as_millis(),
                    t.elapsed().as_millis()
                );
            }
            scores.push(known.iter().map(|k| similarity(k, &e)).fold(-1.0, f32::max));
            if round == 0 {
                known.push(e);
            }
        }
        if round > 0 {
            println!("round {round}: scores {scores:.2?}");
            assert!(scores.iter().all(|s| *s > 0.58));
        }
        drop(s);
        std::thread::sleep(Duration::from_secs(3));
    }
}
