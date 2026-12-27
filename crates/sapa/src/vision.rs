//! Face detection (YuNet) and recognition (SFace), run on the CPU.

use crate::v4l2::Gray;
use anyhow::{ensure, Context, Result};
use std::path::Path;
use tract_onnx::prelude::*;

const DET_W: usize = 640;
const DET_H: usize = 384;
const FACE: usize = 112;
pub const DIM: usize = 128;

type Net = Box<dyn Fn(Tensor) -> TractResult<Vec<Tensor>> + Send + Sync>;
pub type Embedding = Vec<f32>;

pub struct Vision {
    detector: Net,
    recogniser: Net,
}

#[derive(Clone, Debug)]
pub struct Face {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub score: f32,
    /// Eyes, nose tip, mouth corners, left to right in the picture.
    pub points: [(f32, f32); 5],
}

impl Face {
    /// Head turn: 0 when the nose sits midway between the eyes, about ±0.3 at a quarter turn.
    pub fn turn(&self) -> f32 {
        let (l, r, nose) = (self.points[0], self.points[1], self.points[2]);
        let eyes = ((r.0 - l.0).powi(2) + (r.1 - l.1).powi(2)).sqrt().max(1.0);
        (nose.0 - (l.0 + r.0) / 2.0) / eyes
    }
}

fn load(path: &Path, shape: [usize; 4]) -> Result<Net> {
    let model = tract_onnx::onnx()
        .model_for_path(path)
        .with_context(|| format!("read {}", path.display()))?
        .with_input_fact(0, f32::fact(shape).into())?
        .into_optimized()
        .with_context(|| format!("prepare {}", path.display()))?
        .into_runnable()?;
    Ok(Box::new(move |t| Ok(model.run(tvec!(t.into()))?.into_iter().map(|v| v.into_tensor()).collect())))
}

/// The same grey value in all three colour planes.
fn planes(gray: &[f32], h: usize, w: usize) -> Result<Tensor> {
    let mut v = Vec::with_capacity(gray.len() * 3);
    for _ in 0..3 {
        v.extend_from_slice(gray);
    }
    Tensor::from_shape(&[1, 3, h, w], &v)
}

fn floats(t: &Tensor) -> Result<Vec<f32>> {
    Ok(t.try_as_plain_ram()?.as_slice::<f32>()?.to_vec())
}

impl Vision {
    pub fn load(dir: &Path) -> Result<Self> {
        // Loading both at once keeps the first unlock after boot quick.
        std::thread::scope(|s| {
            let rec = s.spawn(|| load(&dir.join("sface.onnx"), [1, 3, FACE, FACE]));
            let detector = load(&dir.join("yunet.onnx"), [1, 3, DET_H, DET_W])?;
            let recogniser = rec.join().expect("model loader panicked")?;
            Ok(Self { detector, recogniser })
        })
    }

    /// Faces in the picture, largest first.
    pub fn detect(&self, g: &Gray) -> Result<Vec<Face>> {
        let scale = (DET_W as f32 / g.w as f32).min(DET_H as f32 / g.h as f32);
        let mut input = vec![0f32; DET_W * DET_H];
        let (w, h) = ((g.w as f32 * scale) as usize, (g.h as f32 * scale) as usize);
        for y in 0..h {
            for x in 0..w {
                input[y * DET_W + x] = if scale == 1.0 {
                    g.px[y * g.w + x] as f32
                } else {
                    sample(g, (x as f32 + 0.5) / scale - 0.5, (y as f32 + 0.5) / scale - 0.5)
                };
            }
        }
        let out = (self.detector)(planes(&input, DET_H, DET_W)?)?;
        ensure!(out.len() == 12, "unexpected detector output");
        let out: Vec<Vec<f32>> = out.iter().map(floats).collect::<Result<_>>()?;
        let mut faces = Vec::new();
        for (i, stride) in [8usize, 16, 32].into_iter().enumerate() {
            let (cls, obj, boxes, kps) = (&out[i], &out[i + 3], &out[i + 6], &out[i + 9]);
            let (cols, s) = (DET_W / stride, stride as f32);
            for n in 0..cls.len() {
                let score = (cls[n].clamp(0.0, 1.0) * obj[n].clamp(0.0, 1.0)).sqrt();
                if score < 0.6 {
                    continue;
                }
                let (c, r) = ((n % cols) as f32, (n / cols) as f32);
                let b = &boxes[n * 4..n * 4 + 4];
                let (w, h) = (b[2].exp() * s, b[3].exp() * s);
                let k = &kps[n * 10..n * 10 + 10];
                let mut points = [(0.0, 0.0); 5];
                for (j, p) in points.iter_mut().enumerate() {
                    *p = ((k[j * 2] + c) * s / scale, (k[j * 2 + 1] + r) * s / scale);
                }
                faces.push(Face {
                    x: ((c + b[0]) * s - w / 2.0) / scale,
                    y: ((r + b[1]) * s - h / 2.0) / scale,
                    w: w / scale,
                    h: h / scale,
                    score,
                    points,
                });
            }
        }
        Ok(suppress(faces))
    }

    pub fn embed(&self, g: &Gray, face: &Face) -> Result<Embedding> {
        let out = (self.recogniser)(planes(&align(g, &face.points), FACE, FACE)?)?;
        let mut v = floats(out.first().context("empty recogniser output")?)?;
        ensure!(v.len() == DIM, "unexpected recogniser output");
        let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
        v.iter_mut().for_each(|x| *x /= norm);
        Ok(v)
    }
}

/// Cosine similarity of two normalised embeddings.
pub fn similarity(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Drops weaker boxes that overlap a stronger one, then sorts by size.
fn suppress(mut faces: Vec<Face>) -> Vec<Face> {
    faces.sort_by(|a, b| b.score.total_cmp(&a.score));
    let mut keep: Vec<Face> = Vec::new();
    for f in faces {
        let overlaps = keep.iter().any(|k| {
            let w = (f.x + f.w).min(k.x + k.w) - f.x.max(k.x);
            let h = (f.y + f.h).min(k.y + k.h) - f.y.max(k.y);
            let shared = w.max(0.0) * h.max(0.0);
            shared / (f.w * f.h + k.w * k.h - shared) > 0.3
        });
        if !overlaps {
            keep.push(f);
        }
    }
    keep.sort_by(|a, b| (b.w * b.h).total_cmp(&(a.w * a.h)));
    keep
}

fn sample(g: &Gray, x: f32, y: f32) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let at = |x: f32, y: f32| {
        if x < 0.0 || y < 0.0 || x >= g.w as f32 || y >= g.h as f32 {
            0.0
        } else {
            g.px[y as usize * g.w + x as usize] as f32
        }
    };
    let top = at(x0, y0) * (1.0 - fx) + at(x0 + 1.0, y0) * fx;
    let bottom = at(x0, y0 + 1.0) * (1.0 - fx) + at(x0 + 1.0, y0 + 1.0) * fx;
    top * (1.0 - fy) + bottom * fy
}

/// Where the recogniser expects eyes, nose and mouth corners in its 112x112 input.
const TEMPLATE: [(f32, f32); 5] =
    [(38.2946, 51.6963), (73.5318, 51.5014), (56.0252, 71.7366), (41.5493, 92.3655), (70.7299, 92.2041)];

/// Rotates, scales and crops the face so its landmarks land on the template.
fn align(g: &Gray, points: &[(f32, f32); 5]) -> Vec<f32> {
    let mean =
        |p: &[(f32, f32); 5]| (p.iter().map(|q| q.0).sum::<f32>() / 5.0, p.iter().map(|q| q.1).sum::<f32>() / 5.0);
    let (ms, mt) = (mean(points), mean(&TEMPLATE));
    // Least-squares similarity transform from template to picture.
    let (mut a, mut b, mut var) = (0.0, 0.0, 0.0);
    for (s, t) in points.iter().zip(&TEMPLATE) {
        let (sx, sy, tx, ty) = (s.0 - ms.0, s.1 - ms.1, t.0 - mt.0, t.1 - mt.1);
        a += sx * tx + sy * ty;
        b += sx * ty - sy * tx;
        var += sx * sx + sy * sy;
    }
    let (a, b) = (a / var.max(1e-6), b / var.max(1e-6));
    let det = (a * a + b * b).max(1e-9);
    let mut out = Vec::with_capacity(FACE * FACE);
    for y in 0..FACE {
        for x in 0..FACE {
            let (dx, dy) = (x as f32 - mt.0, y as f32 - mt.1);
            out.push(sample(g, (a * dx + b * dy) / det + ms.0, (a * dy - b * dx) / det + ms.1));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alignment_is_the_identity_on_the_template() {
        let g = Gray { w: 112, h: 112, px: (0..112 * 112).map(|i| (i % 251) as u8).collect() };
        let out = align(&g, &TEMPLATE);
        // Skip the border, where rounding can fall outside the picture.
        for y in 1..111 {
            for x in 1..111 {
                let i = y * 112 + x;
                assert!((out[i] - g.px[i] as f32).abs() < 0.5, "pixel {x},{y}");
            }
        }
    }

    #[test]
    fn overlapping_boxes_collapse_to_the_best() {
        let f = |x, score| Face { x, y: 0.0, w: 50.0, h: 50.0, score, points: [(0.0, 0.0); 5] };
        let kept = suppress(vec![f(0.0, 0.7), f(4.0, 0.9), f(200.0, 0.8)]);
        assert_eq!(kept.len(), 2);
        assert!(kept.iter().any(|k| k.x == 4.0));
    }

    #[test]
    fn turn_follows_the_nose() {
        let mut f = Face { x: 0.0, y: 0.0, w: 1.0, h: 1.0, score: 1.0, points: TEMPLATE };
        assert!(f.turn().abs() < 0.02);
        f.points[2].0 += 9.0;
        assert!(f.turn() > 0.2);
    }
}
