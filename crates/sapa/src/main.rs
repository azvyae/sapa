use anyhow::{bail, Context, Result};
use sapa::{auth, camera, daemon, enroll, helper, pam, scan, store, sys, vault, vision};
use std::io::Write;
use std::sync::Arc;

const HELP: &str = "\
Sapa: face unlock for Windows Hello infrared cameras

  sapa status          show what is set up
  sapa report          describe the cameras for a bug report (changes nothing)
  sudo sapa scan       find the infrared camera and its light
  sudo sapa add [name] learn your face
  sudo sapa forget     delete your enrolled faces and the stored password
  sudo sapa password   store your login password so the keyring opens too
  sudo sapa test       try to recognise you
  sudo sapa on|off     use face unlock for login, sudo and app prompts, or stop

Or open Sapa from the app menu.";

/// The person behind sudo, not root.
fn account() -> Result<(u32, String)> {
    if sys::euid() != 0 {
        bail!("this needs root, run it with sudo");
    }
    let uid = std::env::var("SUDO_UID").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    Ok((uid, sys::name_of(uid).context("unknown user")?))
}

fn status() -> Result<()> {
    match store::camera()? {
        Some(p) => println!("Camera    {} ({}:{}, interface {})", p.name, p.vid, p.pid, p.interface),
        None => println!("Camera    not set up"),
    }
    if sys::euid() == 0 {
        let (uid, name) = account()?;
        let looks = store::faces(uid, &name)?.map_or(0, |f| f.looks.len());
        println!("Faces     {looks} for {name}");
        println!("Keyring   {}", if vault::exists(uid) { "opens with your face" } else { "password not stored" });
    }
    println!("Unlock    {}", if pam::enabled() { "on" } else { "off" });
    let c = store::config();
    println!("Used for  login {}, sudo {}, apps {}", c.login, c.sudo, c.apps);
    for r in pam::rivals() {
        println!("Warning   {r} is also active and will compete for the camera");
    }
    Ok(())
}

fn read_password() -> Result<vault::Secret> {
    // SAFETY: standard termios calls on stdin with a zeroed struct.
    unsafe {
        let mut old: libc::termios = std::mem::zeroed();
        let tty = libc::tcgetattr(0, &mut old) == 0;
        if tty {
            let mut quiet = old;
            quiet.c_lflag &= !libc::ECHO;
            libc::tcsetattr(0, libc::TCSANOW, &quiet);
        }
        print!("Login password: ");
        std::io::stdout().flush()?;
        let mut line = String::new();
        let r = std::io::stdin().read_line(&mut line);
        if tty {
            libc::tcsetattr(0, libc::TCSANOW, &old);
            println!();
        }
        r?;
        Ok(vault::Secret::new(line.trim_end_matches('\n').as_bytes().to_vec()))
    }
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let never = || false;
    match args.first().map(String::as_str) {
        Some("status") => status()?,
        Some("report") => print!("{}", scan::report()),
        Some("daemon") => daemon::run()?,
        Some("helper") => helper::run()?,
        Some("scan") => {
            account()?;
            println!("Sit in front of the laptop.");
            let f = scan::scan(&mut |m| println!("{m}"), &never, &mut |_| {})?;
            store::save_camera(&f.profile)?;
            println!("Saved. Next: sudo sapa add");
        }
        Some("add") => {
            let (uid, user) = account()?;
            let profile = store::camera()?.context("run first: sudo sapa scan")?;
            let v = vision::Vision::load(&store::models_dir())?;
            let label = args.get(1).map_or("Face", String::as_str);
            let mut last = "";
            let look = enroll::enroll(&v, &profile, label, &never, &mut |e| {
                if let enroll::Event::Progress { step, hint, .. } = e {
                    let text = hint.unwrap_or(step.text());
                    if text != last {
                        println!("{text}");
                        last = text;
                    }
                }
            })?;
            let mut faces = store::faces(uid, &user)?.unwrap_or(store::Faces { user, looks: vec![] });
            faces.looks.push(look);
            store::save_faces(uid, &faces)?;
            println!("Saved. Next: sudo sapa test, then sudo sapa on");
        }
        Some("forget") => {
            let (uid, _) = account()?;
            store::delete_faces(uid)?;
            vault::delete(uid)?;
        }
        Some("password") => {
            let (uid, user) = account()?;
            let p = read_password()?;
            if !vault::password_is_right(&user, &p)? {
                bail!("that is not the login password of {user}");
            }
            vault::seal(uid, &p)?;
            vault::open(uid)?.context("could not read the password back")?;
            println!(
                "Stored{}.",
                if vault::has_tpm() {
                    ", protected by the TPM"
                } else {
                    "; this computer has no TPM, so protection is weak"
                }
            );
        }
        Some("test") => {
            let (uid, user) = account()?;
            let faces = store::faces(uid, &user)?.context("run first: sudo sapa add")?;
            match auth::recognise(|| Ok(Arc::new(vision::Vision::load(&store::models_dir())?)), &faces, &never) {
                Ok(m) => println!("Recognised, score {:.2}, {} ms", m.score, m.took.as_millis()),
                Err(r) => bail!("not recognised: {}", r.code()),
            }
        }
        Some("on") => {
            let (uid, user) = account()?;
            store::faces(uid, &user)?.context("run first: sudo sapa add")?;
            pam::set(true)?;
        }
        Some("off") => {
            account()?;
            pam::set(false)?;
        }
        Some("devices") => {
            for c in camera::candidates() {
                println!("{}{}", c.describe(), if c.hello { ", Windows Hello control" } else { "" });
            }
        }
        Some("--version") => println!("sapa {}", env!("CARGO_PKG_VERSION")),
        None | Some("help" | "--help" | "-h") => println!("{HELP}"),
        Some(other) => bail!("unknown command {other}\n\n{HELP}"),
    }
    Ok(())
}
