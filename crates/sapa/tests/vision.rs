//! Runs the real networks on a public-domain NASA portrait and compares with OpenCV.

use sapa::v4l2::Gray;
use sapa::vision::{similarity, Vision};
use std::path::PathBuf;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}

fn picture(name: &str) -> Gray {
    let b = std::fs::read(fixture(name)).unwrap();
    let head = b"P5\n640 360\n255\n";
    assert!(b.starts_with(head));
    Gray { w: 640, h: 360, px: b[head.len()..].to_vec() }
}

#[test]
fn agrees_with_opencv_and_knows_the_same_person() {
    let v = Vision::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models"))
        .expect("run scripts/fetch-models.sh first");

    let g = picture("face.pgm");
    let faces = v.detect(&g).unwrap();
    assert_eq!(faces.len(), 1);
    let e = v.embed(&g, &faces[0]).unwrap();
    let opencv: Vec<f32> = serde_json::from_slice(&std::fs::read(fixture("face.opencv.json")).unwrap()).unwrap();
    let same = similarity(&e, &opencv);
    assert!(same > 0.98, "differs from OpenCV: {same}");

    let g = picture("face-tilted-dim.pgm");
    let faces = v.detect(&g).unwrap();
    let again = similarity(&e, &v.embed(&g, &faces[0]).unwrap());
    assert!(again > 0.8, "same person scored {again}");

    let blank = Gray { w: 640, h: 360, px: vec![12; 640 * 360] };
    assert!(v.detect(&blank).unwrap().is_empty());
}
