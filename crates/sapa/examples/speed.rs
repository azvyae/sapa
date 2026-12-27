//! Times loading, detection and recognition: `cargo run --release --example speed`

use sapa::v4l2::Gray;
use sapa::vision::Vision;
use std::path::Path;
use std::time::Instant;

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let b = std::fs::read(root.join("tests/fixtures/face.pgm")).unwrap();
    let g = Gray { w: 640, h: 360, px: b[b.len() - 640 * 360..].to_vec() };
    let t = Instant::now();
    let v = Vision::load(&root.join("../../models")).unwrap();
    println!("load       {:4} ms", t.elapsed().as_millis());
    for _ in 0..3 {
        let t = Instant::now();
        let f = v.detect(&g).unwrap();
        let d = t.elapsed().as_millis();
        let t = Instant::now();
        v.embed(&g, &f[0]).unwrap();
        println!("detect {d:4} ms, recognise {:4} ms", t.elapsed().as_millis());
    }
}
