//! Which app a permission dialog belongs to.
//!
//! All a login module learns from polkit is which desktop shows the dialog. The program behind it is
//! named in the message polkit sends to that desktop, so this listens for exactly that message.
//! Without it, for example because `busctl` is missing, every dialog counts as one of a program.

use crate::hand::{self, Process};
use crate::keys::{self, Presses};
use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The request to show a dialog, and the answers. The bus checks the names, so other programs
/// cannot send these.
const MATCHES: [&str; 3] = [
    "--match=type='method_call',sender='org.freedesktop.PolicyKit1',\
        interface='org.freedesktop.PolicyKit1.AuthenticationAgent',member='BeginAuthentication'",
    "--match=type='method_return',destination='org.freedesktop.PolicyKit1'",
    "--match=type='error',destination='org.freedesktop.PolicyKit1'",
];
const FORGET: Duration = Duration::from_secs(3600);

/// One dialog polkit asked for.
#[derive(Clone, Debug)]
pub struct Request {
    /// Polkit's own number for it.
    pub id: String,
    pub message: String,
    /// The asking process and its parents.
    pub line: Vec<Process>,
    pub by_hand: bool,
    at: Duration,
    /// Which desktop was asked, and the number of that message.
    sent: (String, u64),
}

#[derive(Default)]
pub struct Requests {
    open: Mutex<Vec<Request>>,
    listener: Mutex<Option<Child>>,
}

impl Requests {
    /// The dialogs that may be on the screen or waiting for their turn, oldest first.
    pub fn open(&self) -> Vec<Request> {
        let mut l = self.open.lock().unwrap_or_else(|p| p.into_inner());
        l.retain(|r| r.at + FORGET > keys::now() && r.line.first().is_none_or(Process::alive));
        l.clone()
    }

    pub fn done(&self, ids: &[String]) {
        self.open.lock().unwrap_or_else(|p| p.into_inner()).retain(|r| !ids.contains(&r.id));
    }

    fn add(&self, r: Request) {
        let mut l = self.open.lock().unwrap_or_else(|p| p.into_inner());
        if l.len() < 100 {
            l.push(r);
        }
    }

    pub fn stop(&self) {
        if let Some(mut c) = self.listener.lock().unwrap_or_else(|p| p.into_inner()).take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

/// Who answered, and the number of the message it answers.
fn answer(v: &Value) -> Option<(String, u64)> {
    Some((v.get("sender")?.as_str()?.into(), v.get("reply_cookie")?.as_u64()?))
}

/// What the message says: number, text, the process that called polkit and the one it is about.
fn parse(v: &Value) -> Option<(String, String, [i32; 2])> {
    let d = v.get("payload")?.get("data")?;
    let pid = |k: &str| d.get(3)?.get(k)?.as_str()?.parse().ok();
    let pids = [pid("polkit.caller-pid").unwrap_or(0), pid("polkit.subject-pid").unwrap_or(0)];
    Some((d.get(4)?.as_str()?.to_string(), d.get(1)?.as_str()?.to_string(), pids))
}

fn listen(requests: &Requests, presses: &Presses) -> std::io::Result<()> {
    let mut c = Command::new("/usr/bin/busctl")
        .args(["--system", "--json=short"])
        .args(MATCHES)
        .arg("monitor")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let out = c.stdout.take();
    *requests.listener.lock().unwrap_or_else(|p| p.into_inner()) = Some(c);
    for text in BufReader::new(out.ok_or(std::io::ErrorKind::BrokenPipe)?).lines() {
        let at = keys::now();
        let Ok(v) = serde_json::from_str::<Value>(&text?) else { continue };
        if let Some(a) = answer(&v) {
            requests.open.lock().unwrap_or_else(|p| p.into_inner()).retain(|r| r.sent != a);
            continue;
        }
        let Some((id, message, pids)) = parse(&v) else { continue };
        let sent = (v["destination"].as_str().unwrap_or("").to_string(), v["cookie"].as_u64().unwrap_or(0));
        // Services such as snapd ask for the app that called them. Then that app counts.
        let line = pids.map(hand::line).into_iter().find(|l| l.first().is_some_and(|p| p.uid != 0)).unwrap_or_default();
        let by_hand = hand::by_hand(&line, at, presses);
        requests.add(Request { id, message, line, by_hand, at, sent });
    }
    requests.stop();
    Ok(())
}

pub fn watch(requests: Arc<Requests>, presses: Arc<Presses>) {
    std::thread::spawn(move || loop {
        if let Err(e) = listen(&requests, &presses) {
            eprintln!("app prompts: {e}. Each counts as one of a program.");
        }
        // The bus was restarted, or this system has no busctl.
        std::thread::sleep(Duration::from_secs(10));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_message_to_the_desktop() {
        let m = r#"{"type":"method_call","cookie":70,"sender":":1.9","destination":":1.40","member":"BeginAuthentication","payload":{"type":"sssa{ss}sa(sa{sv})","data":["org.freedesktop.policykit.exec","Authentication is needed to run `/usr/bin/true' as the super user","",{"polkit.caller-pid":"312","polkit.subject-pid":"311","program":"/usr/bin/true"},"7-abc",[["unix-user",{"uid":{"type":"u","data":1000}}]]]}}"#;
        let value = |t: &str| serde_json::from_str::<Value>(t).unwrap();
        let (id, text, pids) = parse(&value(m)).unwrap();
        assert!(answer(&value(m)).is_none());
        let reply = r#"{"type":"method_return","cookie":9,"reply_cookie":70,"sender":":1.40","destination":":1.9"}"#;
        assert_eq!(answer(&value(reply)), Some((":1.40".into(), 70)));
        assert_eq!((id.as_str(), pids), ("7-abc", [312, 311]));
        assert!(text.starts_with("Authentication is needed"));
        assert!(parse(&value("1")).is_none() && parse(&value(r#"{"payload":{"data":[]}}"#)).is_none());
    }

    #[test]
    fn a_dialog_is_over_when_its_program_is() {
        let me = hand::line(std::process::id() as i32);
        let request = |id: &str, line: Vec<Process>| Request {
            id: id.into(),
            message: String::new(),
            line,
            by_hand: false,
            at: keys::now(),
            sent: (String::new(), 0),
        };
        let mut gone = me.clone();
        gone[0].started += Duration::from_secs(5);
        let r = Requests::default();
        for (id, l) in [("here", me), ("gone", gone), ("unknown", vec![])] {
            r.add(request(id, l));
        }
        let ids = || r.open().iter().map(|r| r.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(), ["here", "unknown"]);
        r.done(&["here".into()]);
        assert_eq!(ids(), ["unknown"]);
    }
}
