//! Root side of the setup app: JSON lines on stdin and stdout.
//!
//! The app starts it once through pkexec, so one password covers a whole setup.
//! It only ever works on the account that asked (`PKEXEC_UID`). The camera, the switches and
//! turning face unlock on or off concern every account, so those need an administrator's account:
//! approving somebody's own face must not hand them the whole computer.

use crate::camera::Session;
use crate::enroll::{enroll, Event};
use crate::light::Gate;
use crate::store::{self, models_dir, Config, Faces};
use crate::v4l2::Gray;
use crate::vault::{self, Secret};
use crate::vision::{Face, Vision};
use crate::{pam, scan, sys};
use anyhow::{bail, Context, Result};
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "kebab-case")]
enum Request {
    Status,
    Scan {
        #[serde(default)]
        self_lit: bool,
    },
    Enroll {
        label: String,
        #[serde(default)]
        replace: bool,
    },
    Test,
    SetPassword {
        password: String,
    },
    ForgetPassword,
    Config {
        config: Config,
    },
    RemoveLook {
        index: usize,
    },
    Enable,
    Disable,
    Cancel,
}

impl Request {
    fn concerns_everyone(&self) -> bool {
        matches!(self, Self::Scan { .. } | Self::Config { .. } | Self::Enable | Self::Disable)
    }
}

fn send(v: Value) {
    let mut o = std::io::stdout().lock();
    let _ = writeln!(o, "{v}");
    let _ = o.flush();
}

fn base64(b: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            s.push(if i <= c.len() { T[(n >> (18 - 6 * i)) as usize & 63] as char } else { '=' });
        }
    }
    s
}

/// Sends a half-size preview, at most ten a second.
struct Preview(Instant);

impl Preview {
    fn new() -> Self {
        Self(Instant::now() - Duration::from_secs(1))
    }
    fn show(&mut self, g: &Gray, face: Option<&Face>) {
        if self.0.elapsed() < Duration::from_millis(90) {
            return;
        }
        self.0 = Instant::now();
        let (w, h) = (g.w / 2, g.h / 2);
        let px: Vec<u8> = (0..w * h).map(|i| g.px[(i / w * 2) * g.w + (i % w) * 2]).collect();
        let face = face.map(|f| [f.x / 2.0, f.y / 2.0, f.w / 2.0, f.h / 2.0]);
        send(json!({"ev": "frame", "w": w, "h": h, "data": base64(&px), "face": face}));
    }
}

struct Account {
    uid: u32,
    name: String,
    stop: Arc<AtomicBool>,
    vision: Option<Vision>,
}

impl Account {
    fn vision(&mut self) -> Result<&Vision> {
        if self.vision.is_none() {
            self.vision = Some(Vision::load(&models_dir())?);
        }
        self.vision.as_ref().context("models not loaded")
    }

    fn status(&self) -> Result<Value> {
        let faces = store::faces(self.uid, &self.name)?;
        let camera = store::camera()?;
        Ok(json!({
            "ev": "status",
            "admin": sys::is_admin(self.uid),
            "screens": camera.as_ref().is_none_or(|c| c.refuses_screens()),
            "camera": camera,
            "looks": faces.map(|f| f.looks.iter().map(|l| json!({"label": l.label, "created": l.created})).collect::<Vec<_>>()).unwrap_or_default(),
            "password": vault::exists(self.uid, &self.name),
            "tpm": vault::has_tpm(),
            "enabled": pam::enabled(),
            "rivals": pam::rivals(),
            "config": store::config(),
        }))
    }

    fn run(&mut self, r: Request) -> Result<()> {
        if r.concerns_everyone() && !sys::is_admin(self.uid) {
            bail!("This changes face unlock for everyone. An administrator has to do it from their own account.");
        }
        let stop = self.stop.clone();
        let stop = move || stop.load(Ordering::Relaxed);
        match r {
            Request::Status | Request::Cancel => {}
            Request::Scan { self_lit } => {
                let mut preview = Preview::new();
                let f = scan::scan(
                    scan::How { self_lit, external: false },
                    &mut |m| send(json!({"ev": "log", "text": m})),
                    &stop,
                    &mut |g| preview.show(g, None),
                )?;
                store::save_camera(&f.profile)?;
                send(
                    json!({"ev": "found", "camera": f.profile, "lit": f.light.lit, "dark": f.light.dark, "controlled": f.controlled}),
                );
            }
            Request::Enroll { label, replace } => {
                let profile = store::camera()?.context("Find the camera first")?;
                let mut preview = Preview::new();
                let look = enroll(self.vision()?, &profile, &label, &stop, &mut |e| match e {
                    Event::Frame(g, f) => preview.show(g, f),
                    Event::Progress { step, done, total, hint } => {
                        send(json!({"ev": "progress", "text": step.text(), "done": done, "total": total, "hint": hint}))
                    }
                })?;
                let mut faces = match store::faces(self.uid, &self.name)? {
                    Some(f) if !replace => f,
                    _ => Faces { user: self.name.clone(), looks: vec![] },
                };
                faces.looks.push(look);
                store::save_faces(self.uid, &faces)?;
            }
            Request::Test => self.test(&stop)?,
            Request::SetPassword { password } => {
                let p = Secret::new(password.into_bytes());
                if !vault::password_is_right(&self.name, &p)? {
                    bail!("That is not your login password.");
                }
                vault::seal(self.uid, &self.name, &p)?;
                // Prove it can be read back before promising anything.
                let back = vault::open(self.uid, &self.name)?.context("the stored password is missing")?;
                if back.bytes() != p.bytes() {
                    vault::delete(self.uid, &self.name)?;
                    bail!("The password could not be stored safely.");
                }
            }
            Request::ForgetPassword => vault::delete(self.uid, &self.name)?,
            Request::Config { config } => {
                store::save_config(&config)?;
                pam::let_agents_ask()?;
            }
            Request::RemoveLook { index } => {
                if let Some(mut f) = store::faces(self.uid, &self.name)? {
                    if index < f.looks.len() {
                        f.looks.remove(index);
                    }
                    if f.looks.is_empty() {
                        store::delete_faces(self.uid)?;
                    } else {
                        store::save_faces(self.uid, &f)?;
                    }
                }
            }
            Request::Enable => {
                store::faces(self.uid, &self.name)?.context("Add your face first")?;
                pam::set(true)?;
            }
            Request::Disable => pam::set(false)?,
        }
        send(self.status()?);
        Ok(())
    }

    /// Runs the camera for up to eight seconds and reports the best score.
    fn test(&mut self, stop: &dyn Fn() -> bool) -> Result<()> {
        let faces = store::faces(self.uid, &self.name)?.context("Add your face first")?;
        let profile = store::camera()?.context("Find the camera first")?;
        let need = store::config().strictness.threshold();
        let vision = self.vision()?;
        let started = Instant::now();
        let mut session = Session::open(&profile, Duration::from_secs(2))?;
        let (mut gate, mut preview, mut best) = (Gate::new(profile.pattern), Preview::new(), -1.0f32);
        while started.elapsed() < Duration::from_secs(8) && !stop() {
            let Some(g) = gate.pass(session.frame()?) else { continue };
            let found = vision.detect(&g)?;
            preview.show(&g, found.first());
            if let Some(f) = found.first().filter(|f| f.score > 0.7 && gate.lit_by_us(&g, (f.x, f.y, f.w, f.h))) {
                best = best.max(faces.best_match(&vision.embed(&g, f)?));
                if best >= need {
                    break;
                }
            }
        }
        send(
            json!({"ev": "tested", "ok": best >= need, "score": best, "need": need, "ms": started.elapsed().as_millis() as u64}),
        );
        Ok(())
    }
}

pub fn run() -> Result<()> {
    if sys::euid() != 0 {
        bail!("this command is started by the Sapa app");
    }
    let uid: u32 = std::env::var("PKEXEC_UID").ok().and_then(|v| v.parse().ok()).context("PKEXEC_UID is not set")?;
    let name = sys::name_of(uid).context("unknown user")?;
    let stop = Arc::new(AtomicBool::new(false));
    let mut account = Account { uid, name, stop: stop.clone(), vision: None };
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(|l| l.ok()) {
            match serde_json::from_str::<Request>(&line) {
                Ok(Request::Cancel) => stop.store(true, Ordering::Relaxed),
                Ok(r) => {
                    stop.store(false, Ordering::Relaxed);
                    if tx.send(r).is_err() {
                        return;
                    }
                }
                Err(e) => send(json!({"ev": "error", "text": format!("bad request: {e}")})),
            }
        }
        // The app closed: end a running scan as well.
        stop.store(true, Ordering::Relaxed);
    });
    for r in rx {
        if let Err(e) = account.run(r) {
            send(json!({"ev": "error", "text": format!("{e:#}"), "confirm_light": e.is::<scan::NeedsEyes>()}));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_known_values() {
        for (i, o) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foobar", "Zm9vYmFy")] {
            assert_eq!(base64(i.as_bytes()), o);
        }
    }

    #[test]
    fn a_plain_account_can_only_touch_its_own_things() {
        let all = |l: &str| serde_json::from_str::<Request>(l).unwrap().concerns_everyone();
        for l in [r#"{"cmd":"scan"}"#, r#"{"cmd":"enable"}"#, r#"{"cmd":"disable"}"#, r#"{"cmd":"config","config":{}}"#]
        {
            assert!(all(l), "{l}");
        }
        for l in [r#"{"cmd":"test"}"#, r#"{"cmd":"forget-password"}"#, r#"{"cmd":"enroll","label":"Me"}"#] {
            assert!(!all(l), "{l}");
        }
    }

    #[test]
    fn understands_the_app() {
        for l in [
            r#"{"cmd":"scan"}"#,
            r#"{"cmd":"enroll","label":"Me"}"#,
            r#"{"cmd":"set-password","password":"x"}"#,
            r#"{"cmd":"config","config":{"admin":false}}"#,
            r#"{"cmd":"remove-look","index":0}"#,
        ] {
            assert!(serde_json::from_str::<Request>(l).is_ok(), "{l}");
        }
    }
}
