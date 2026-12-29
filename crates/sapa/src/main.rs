use anyhow::{bail, Context, Result};
use sapa::{ask, auth, camera, daemon, enroll, helper, pam, scan, store, sys, usb, vault, vision};
use std::io::Write;
use std::sync::Arc;

const HELP: &str = "\
Sapa: face unlock for Windows Hello infrared cameras

  sapa status          show what is set up
  sapa report          describe the cameras for a bug report (changes nothing)
  sudo sapa scan       find the infrared camera and its light
                       (--external: also try cameras you plugged in,
                       --light-is-on: you saw its red light yourself)
  sudo sapa add [name] learn your face
  sudo sapa forget     delete your enrolled faces and the stored password
  sudo sapa password   store your login password so the keyring opens too
  sudo sapa test       try to recognise you
  sudo sapa on|off     use face unlock for login, sudo and app prompts, or stop
  sapa agents          what to tell an AI agent, so it asks you through Sapa

Or open Sapa from the app menu.";

/// The person behind sudo, not root.
fn account() -> Result<(u32, String)> {
    if sys::euid() != 0 {
        bail!("this needs root, run it with sudo");
    }
    let uid = std::env::var("SUDO_UID").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    Ok((uid, sys::name_of(uid).context("unknown user")?))
}

const AGENTS: &str = "\
Administrator rights on this computer go through Sapa, which asks me in a window and then checks my face.
- Run the command itself with `sudo -n`. Never ask me for a password, and do not test with `sudo -n true` first.
- Say why: `SAPA_REASON=\"one short sentence\" sudo -n <command>`. I see the reason and the whole command.
- Every call asks me again, so put steps that belong together into one call. Give it 90 seconds.
- If it fails, I declined or was away. Do not try again on your own. Tell me what you needed.";

fn on_off(b: bool) -> &'static str {
    if b {
        "on"
    } else {
        "off"
    }
}

/// Brings files from older versions up to date. Run by the package after an upgrade.
fn migrate() -> Result<()> {
    account()?;
    // One damaged file must not keep the others from being updated.
    let camera = || -> Result<()> {
        let Some(mut p) = store::camera()? else { return Ok(()) };
        if !p.migrate(&usb::nodes()) {
            bail!("the camera was not found, open Sapa and search for it again");
        }
        store::save_camera(&p)
    };
    let vaults = std::fs::read_dir(store::VAULT).into_iter().flatten().flatten().filter_map(|e| {
        let uid = e.file_name().to_string_lossy().strip_suffix(".cred")?.parse().ok()?;
        Some(match sys::name_of(uid) {
            Some(user) => vault::migrate(uid, &user),
            None => std::fs::remove_file(e.path()).map_err(Into::into),
        })
    });
    let done: Vec<Result<()>> = [camera(), store::save_config(&store::config()), pam::refresh(), pam::let_agents_ask()]
        .into_iter()
        .chain(vaults)
        .collect();
    let problems: Vec<String> = done.into_iter().filter_map(|r| Some(format!("{:#}", r.err()?))).collect();
    if !problems.is_empty() {
        bail!("{}", problems.join("; "));
    }
    Ok(())
}

fn status() -> Result<()> {
    match store::camera()? {
        Some(p) => {
            println!("Camera    {} ({}:{}, interface {})", p.name, p.vid, p.pid, p.interface);
            if !p.refuses_screens() {
                println!("Warning   this camera cannot tell a face on a screen from a real one");
            }
        }
        None => println!("Camera    not set up"),
    }
    if sys::euid() == 0 {
        let (uid, name) = account()?;
        let looks = store::faces(uid, &name)?.map_or(0, |f| f.looks.len());
        println!("Faces     {looks} for {name}");
        println!(
            "Keyring   {}",
            if vault::exists(uid, &name) { "opens with your face" } else { "password not stored" }
        );
    }
    println!("Unlock    {}", if pam::enabled() { "on" } else { "off" });
    let c = store::config();
    println!("Used for  login {}, administrator rights {}", on_off(c.login), on_off(c.admin));
    println!("Agents    {}", if c.admin && c.programs { "may ask you in a window" } else { "need your password" });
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
    // pkexec passes the caller's umask on, and files written here must not be open to others.
    // SAFETY: always succeeds.
    unsafe { libc::umask(0o022) };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let never = || false;
    match args.first().map(String::as_str) {
        Some("status") => status()?,
        Some("report") => {
            print!("{}", scan::report());
            // Not part of the report itself, so it does not end up in a pipe or the form.
            eprintln!("\nPaste this into https://github.com/azvyae/sapa/issues/new?template=device.yml");
        }
        Some("daemon") => daemon::run()?,
        Some("helper") => helper::run()?,
        // Started by systemd when the service has a question.
        Some("window") => ask::run()?,
        Some("agents") => println!("{AGENTS}"),
        Some("migrate") => migrate()?,
        // Run by the package when authselect was updated.
        Some("refresh") => {
            account()?;
            pam::refresh()?;
        }
        Some("scan") => {
            account()?;
            println!("Sit in front of the laptop.");
            let has = |f: &str| args.iter().any(|a| a == f);
            let how = scan::How { external: has("--external"), self_lit: has("--light-is-on") };
            let f = scan::scan(how, &mut |m| println!("{m}"), &never, &mut |_| {})?;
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
            let (uid, user) = account()?;
            store::delete_faces(uid)?;
            vault::delete(uid, &user)?;
        }
        Some("password") => {
            let (uid, user) = account()?;
            let p = read_password()?;
            if !vault::password_is_right(&user, &p)? {
                bail!("that is not the login password of {user}");
            }
            vault::seal(uid, &user, &p)?;
            vault::open(uid, &user)?.context("could not read the password back")?;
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
            for c in camera::candidates(true) {
                println!("{}{}", c.describe(), if c.hello { ", Windows Hello control" } else { "" });
            }
        }
        Some("--version") => println!("sapa {}", env!("CARGO_PKG_VERSION")),
        None | Some("help" | "--help" | "-h") => println!("{HELP}"),
        Some(other) => bail!("unknown command {other}\n\n{HELP}"),
    }
    Ok(())
}
