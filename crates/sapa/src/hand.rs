//! Did the person at the laptop ask for administrator rights, or did a program?
//!
//! A face check needs nothing from the person in front of the camera. So a program that asks on its
//! own would get a silent yes. A request counts as made by hand only if a real key or button was
//! pressed right before it, in the place it came from: a command typed at a shell prompt, or an app
//! that was open or opened when it was clicked. Anything unclear counts as a program.

use crate::keys::{Key, Press, Presses};
use std::fs;
use std::time::Duration;

/// One process, as `/proc` describes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Process {
    pub pid: i32,
    /// The account that started it, also for setuid programs.
    pub uid: u32,
    pub name: String,
    pub args: Vec<String>,
    /// Since boot.
    pub started: Duration,
    parent: i32,
    group: i32,
    session: i32,
    /// 0 without a terminal.
    tty: i32,
    /// The process group in front of the terminal.
    front: i32,
    /// The last part of the control group, which systemd names after an app or a service.
    unit: String,
}

impl Process {
    pub fn read(pid: i32) -> Option<Self> {
        let file = |f: &str| fs::read(format!("/proc/{pid}/{f}")).map(|b| String::from_utf8_lossy(&b).into_owned());
        let mut p = Self::parse(pid, &file("stat").ok()?)?;
        p.uid = file("status")
            .ok()?
            .lines()
            .find_map(|l| l.strip_prefix("Uid:")?.split_whitespace().next()?.parse().ok())?;
        p.args = file("cmdline").ok()?.split_terminator('\0').map(String::from).collect();
        p.unit = file("cgroup").ok()?.trim().rsplit('/').next().unwrap_or("").to_string();
        Some(p)
    }

    fn parse(pid: i32, stat: &str) -> Option<Self> {
        // The name is in brackets and may contain anything, brackets too.
        let (name, rest) = (stat.split_once('(')?.1, stat.rsplit_once(')')?.1);
        let name = name.rsplit_once(')')?.0.to_string();
        let f: Vec<i64> = rest.split_whitespace().skip(1).map(|x| x.parse().unwrap_or(-1)).collect();
        // SAFETY: always succeeds.
        let per_second = unsafe { libc::sysconf(libc::_SC_CLK_TCK) }.max(1) as u64;
        let ticks = u64::try_from(*f.get(18)?).ok()?;
        Some(Self {
            pid,
            name,
            parent: f[0] as i32,
            group: f[1] as i32,
            session: f[2] as i32,
            tty: f[3] as i32,
            front: f[4] as i32,
            started: Duration::from_millis(ticks * 1000 / per_second),
            ..Self::default()
        })
    }

    /// Whether this very process still runs, not another one with its number.
    pub fn alive(&self) -> bool {
        fs::read_to_string(format!("/proc/{}/stat", self.pid))
            .ok()
            .and_then(|s| Self::parse(self.pid, &s))
            .is_some_and(|p| p.started == self.started)
    }

    /// Names this program could be known by: its own, and that of the script it runs.
    fn names(&self) -> impl Iterator<Item = &str> {
        let script = INTERPRETERS.iter().any(|i| self.name.starts_with(i)).then(|| self.script()).flatten();
        [Some(self.name.as_str()), self.args.first().map(|a| base(a)), script].into_iter().flatten()
    }

    fn known(&self, list: &[(&str, &'static str)]) -> Option<&'static str> {
        self.names().find_map(|n| list.iter().find(|(k, _)| *k == n).map(|(_, v)| *v))
    }

    /// The file a shell or another interpreter was started with.
    fn script(&self) -> Option<&str> {
        let first = self.args.get(1).filter(|a| !a.starts_with('-') && !a.is_empty())?;
        let name = base(first);
        Some(name.strip_suffix(".js").or(name.strip_suffix(".mjs")).unwrap_or(name))
    }

    fn is_shell(&self) -> bool {
        SHELLS.contains(&self.name.as_str())
    }
}

fn base(path: &str) -> &str {
    path.trim_start_matches('-').rsplit('/').next().unwrap_or(path)
}

/// A process, its parent, and so on up to the first one.
pub fn line(pid: i32) -> Vec<Process> {
    let mut all: Vec<Process> = Vec::new();
    let mut next = pid;
    while next > 0 && all.len() < 64 {
        let Some(p) = Process::read(next) else { break };
        next = p.parent;
        all.push(p);
    }
    all
}

const SHELLS: [&str; 12] =
    ["bash", "zsh", "fish", "sh", "dash", "ksh", "mksh", "nu", "elvish", "xonsh", "tcsh", "busybox"];
const INTERPRETERS: [&str; 6] = ["node", "bun", "deno", "python", "MainThread", "ruby"];

/// AI agents, by the name of their program.
const AGENTS: [(&str, &str); 17] = [
    ("claude", "Claude Code"),
    ("codex", "Codex"),
    ("opencode", "OpenCode"),
    ("gemini", "Gemini CLI"),
    ("copilot", "GitHub Copilot"),
    ("cursor-agent", "Cursor"),
    ("aider", "Aider"),
    ("goose", "Goose"),
    ("amp", "Amp"),
    ("crush", "Crush"),
    ("droid", "Droid"),
    ("qwen", "Qwen Code"),
    ("kimi", "Kimi"),
    ("auggie", "Auggie"),
    ("cline", "Cline"),
    ("openclaw", "OpenClaw"),
    ("hermes", "Hermes"),
];
/// Apps that agents run in. What they ask for is rarely what was clicked.
const AGENT_APPS: [(&str, &str); 8] = [
    ("t3code", "T3 Code"),
    ("t3", "T3 Code"),
    ("cursor", "Cursor"),
    ("windsurf", "Windsurf"),
    ("code", "VS Code"),
    ("codium", "VSCodium"),
    ("zed-editor", "Zed"),
    ("claude-desktop", "Claude"),
];

/// What starts an app when its icon is clicked.
const LAUNCHERS: [&str; 14] = [
    "systemd",
    "gnome-shell",
    "plasmashell",
    "kwin_wayland",
    "krunner",
    "sway",
    "Hyprland",
    "niri",
    "labwc",
    "wayfire",
    "river",
    "cosmic-panel",
    "cosmic-launcher",
    "cinnamon",
];

/// Enter to the start of the command. Shells start it within a few milliseconds.
const TYPED: Duration = Duration::from_millis(700);
/// A click to the request it causes.
const CLICKED: Duration = Duration::from_secs(3);
/// A click on an icon to the start of the app, and from there to its first request.
const OPENED: Duration = Duration::from_secs(2);
const READY: Duration = Duration::from_secs(20);
/// Start times are counted in steps of 10 ms and rounded down.
const STEP: Duration = Duration::from_millis(20);

/// The latest press in the time `within` before something happened.
fn pressed(presses: &[Press], keys: &[Key], before: Duration, within: Duration) -> Option<Press> {
    let fits = |p: &&Press| keys.contains(&p.key) && p.at <= before + STEP && p.at + within >= before;
    presses.iter().filter(fits).max_by_key(|p| p.at).copied()
}

/// Whether the person at the laptop caused a request that `line[0]` made at `at`.
pub fn by_hand(line: &[Process], at: Duration, presses: &Presses) -> bool {
    cause(line, at, &presses.list()).is_some_and(|p| presses.take(p))
}

/// The key or button that caused a request, if one did.
fn cause(line: &[Process], at: Duration, presses: &[Press]) -> Option<Press> {
    match line.first()? {
        p if p.tty != 0 => typed(line, presses),
        // An app that runs pkexec asks through it.
        p if p.name == "pkexec" => clicked(&line[1..], at, presses),
        _ => clicked(line, at, presses),
    }
}

/// A command somebody typed at a prompt, and not one a script runs.
fn typed(line: &[Process], presses: &[Press]) -> Option<Press> {
    let [command, shell, ..] = line else { return None };
    // An interactive shell gives each command a process group of its own and puts it in front.
    // A script, or a shell started for one command, does not.
    let one_command = shell.args.iter().skip(1).any(|a| a.starts_with('-') && !a.starts_with("--") && a.contains('c'));
    let at_a_prompt = shell.is_shell()
        && !one_command
        && (shell.tty, shell.session) == (command.tty, command.session)
        && shell.group != command.group
        && command.group == command.front;
    if !at_a_prompt || line.iter().any(|p| p.known(&AGENTS).is_some()) {
        return None;
    }
    pressed(presses, &[Key::Enter], command.started, TYPED)
}

/// An app somebody clicked in, or just opened.
fn clicked(line: &[Process], at: Duration, presses: &[Press]) -> Option<Press> {
    let click = [Key::Click, Key::Enter];
    let last = pressed(presses, &click, at, CLICKED);
    let top = line.iter().position(|p| LAUNCHERS.contains(&p.name.as_str()))?;
    if top == 0 {
        // The desktop itself, for example its network menu. Not the service manager.
        return last.filter(|_| line[0].name != "systemd");
    }
    let app = &line[..top];
    let first = &app[top - 1];
    // Apps are started by a script at most. A shell further down runs commands for someone else.
    let commands = app[..top - 1].iter().any(Process::is_shell) || (top == 1 && first.is_shell());
    let agent = app.iter().any(|p| p.known(&AGENTS).or(p.known(&AGENT_APPS)).is_some());
    // The names systemd and snapd give to apps. Timers and services have others. Some apps, such as
    // GNOME's settings, are started by the session bus and stay in its unit.
    let is_app = ["app-", "snap.", "dbus-", "dbus."].iter().any(|s| first.unit.starts_with(s));
    if commands || agent || !is_app || app.iter().any(|p| p.tty != 0) {
        return None;
    }
    let running = last.filter(|p| app[0].started <= p.at);
    running.or_else(|| pressed(presses, &click, first.started, OPENED).filter(|_| first.started + READY >= at))
}

/// Whether a slider that was moved for the last `slide` was moved with a real device.
pub fn moved(presses: &[Press], now: Duration, slide: Duration) -> bool {
    let slide = slide.min(Duration::from_secs(20)) + Duration::from_millis(300);
    pressed(presses, &[Key::Click, Key::Touch, Key::Right], now, slide).is_some()
}

/// Who asks, in words: the agent or the script, and the app it runs in.
pub fn who(line: &[Process]) -> String {
    let above = line.get(1..).unwrap_or(&[]);
    let top = above.iter().position(|p| LAUNCHERS.contains(&p.name.as_str())).unwrap_or(above.len());
    let above = &above[..top];
    let app = above.iter().find_map(|p| p.known(&AGENT_APPS));
    let agent = above.iter().find_map(|p| p.known(&AGENTS)).map(String::from);
    let service = line
        .first()
        .map(|p| p.unit.as_str())
        .filter(|u| u.ends_with(".service") && !u.starts_with("app-") && !u.starts_with("dbus"));
    // The nearest script or program. A plain shell says nothing about who used it.
    let nearest = || {
        let own = above.iter().filter(|p| p.known(&AGENT_APPS).is_none());
        own.filter_map(|p| if p.is_shell() { p.script() } else { p.names().last() }).next()
    };
    // An app that asks polkit by itself. sudo and pkexec only ask for others.
    let itself = || line.first().filter(|p| !["sudo", "sudo-rs", "doas", "pkexec"].contains(&p.name.as_str()));
    let asks =
        agent.or_else(|| service.or_else(nearest).or(itself().map(|p| p.name.as_str())).map(|name| plain(name, 60)));
    match (asks, app) {
        (Some(a), Some(b)) if a != b => format!("{a} in {b}"),
        (Some(a), _) => a,
        (None, Some(b)) => b.into(),
        (None, None) => "A program".into(),
    }
}

/// The command as it could be typed again.
pub fn command(p: &Process) -> String {
    let fine = |c: char| c.is_ascii_alphanumeric() || "-_./:=@%+,~".contains(c);
    let quoted = |a: &String| {
        if !a.is_empty() && a.chars().all(fine) {
            a.clone()
        } else {
            format!("'{}'", a.replace('\'', r"'\''"))
        }
    };
    plain(&p.args.iter().map(quoted).collect::<Vec<_>>().join(" "), 6000)
}

/// Why it asks, if it says so in `SAPA_REASON`.
pub fn reason(pid: i32) -> Option<String> {
    let env = fs::read(format!("/proc/{pid}/environ")).ok()?;
    let r = env.split(|b| *b == 0).find_map(|v| v.strip_prefix(b"SAPA_REASON="))?;
    let r = plain(&String::from_utf8_lossy(r), 300).replace('\n', " ");
    Some(r.trim().to_string()).filter(|r| !r.is_empty())
}

/// The folder a command runs in, which decides what `./install.sh` is.
pub fn folder(pid: i32) -> Option<String> {
    Some(plain(&fs::read_link(format!("/proc/{pid}/cwd")).ok()?.to_string_lossy(), 300))
}

/// Shows characters that would hide or reorder others, and says how much was left out.
pub fn plain(text: &str, max: usize) -> String {
    let mut out = String::new();
    for c in text.chars().take(max) {
        let hidden = matches!(c, '\u{ad}' | '\u{61c}' | '\u{115f}' | '\u{1160}' | '\u{180e}' | '\u{200b}'..='\u{200f}'
            | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{3164}' | '\u{feff}' | '\u{ffa0}'
            | '\u{fff9}'..='\u{fffb}' | '\u{e0000}'..='\u{e0fff}');
        match c {
            '\n' => out.push('\n'),
            '\t' => out.push(' '),
            c if c.is_control() || hidden => out.extend(c.escape_unicode()),
            c => out.push(c),
        }
    }
    let more = text.chars().count().saturating_sub(max);
    if more > 0 {
        out.push_str(&format!("\n[{more} more characters are not shown]"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }
    const NOW: Duration = ms(1_000_000);

    fn press(key: Key, before: u64) -> Press {
        Press { key, at: NOW - ms(before) }
    }

    /// name, arguments, age in ms, process group, session, terminal; the asking process first.
    fn chain(list: &[(&str, &str, u64, i32, i32, i32)]) -> Vec<Process> {
        let n = list.len() as i32;
        list.iter()
            .enumerate()
            .map(|(i, (name, args, age, group, session, tty))| Process {
                pid: n - i as i32,
                parent: n - i as i32 - 1,
                name: name.to_string(),
                args: args.split(' ').map(String::from).collect(),
                started: NOW - ms(*age),
                group: *group,
                session: *session,
                tty: *tty,
                front: list[0].3,
                uid: 1000,
                unit: "app-org.example.Thing-77.scope".into(),
            })
            .collect()
    }
    const OLD: u64 = 500_000;

    fn by_hand(line: &[Process], at: Duration, presses: &[Press]) -> bool {
        cause(line, at, presses).is_some()
    }

    #[test]
    fn a_command_typed_at_a_prompt_is_by_hand() {
        let l = chain(&[
            ("sudo", "sudo apt update", 10, 50, 40, 7),
            ("bash", "bash", OLD, 40, 40, 7),
            ("ptyxis-agent", "ptyxis-agent", OLD, 30, 30, 0),
            ("systemd", "systemd --user", OLD, 1, 1, 0),
        ]);
        assert!(by_hand(&l, NOW, &[press(Key::Enter, 25)]));
        // In T3 Code's own terminal as well: typing there is still typing.
        let mut t3 = l.clone();
        t3[2].name = "t3code".into();
        assert!(by_hand(&t3, NOW, &[press(Key::Enter, 25)]));
        // Something typed the command into the terminal, or the last Enter was for something else.
        assert!(!by_hand(&l, NOW, &[]));
        assert!(!by_hand(&l, NOW, &[press(Key::Enter, 5000)]));
        assert!(!by_hand(&l, NOW, &[press(Key::Click, 25)]));
        // A later press does not take away the one that counts.
        let later = Press { key: Key::Enter, at: NOW + ms(500) };
        assert!(by_hand(&l, NOW, &[press(Key::Enter, 25), later]) && !by_hand(&l, NOW, &[later]));
    }

    #[test]
    fn one_press_is_good_for_one_request() {
        let l = chain(&[("sudo", "sudo id", 10, 50, 40, 7), ("bash", "bash", OLD, 40, 40, 7)]);
        let p = Presses::default();
        p.add(Key::Enter, NOW - ms(25));
        assert!(super::by_hand(&l, NOW, &p) && !super::by_hand(&l, NOW, &p));
    }

    #[test]
    fn a_script_is_not_by_hand_even_right_after_enter() {
        let enter = [press(Key::Enter, 60)];
        // ./deploy.sh: the script's commands stay in its process group.
        let script = chain(&[
            ("sudo", "sudo systemctl restart x", 10, 45, 40, 7),
            ("bash", "/bin/bash ./deploy.sh", 50, 45, 40, 7),
            ("bash", "bash", OLD, 40, 40, 7),
        ]);
        assert!(!by_hand(&script, NOW, &enter));
        // A program that gives its command a terminal: the shell replaced itself with sudo.
        let pty = chain(&[("sudo", "sudo id", 10, 50, 50, 9), ("codex", "codex", OLD, 40, 40, 7)]);
        assert!(!by_hand(&pty, NOW, &enter));
        // An agent that keeps an interactive shell open.
        let held = chain(&[
            ("sudo", "sudo id", 10, 60, 50, 9),
            ("bash", "bash", OLD, 50, 50, 9),
            ("codex", "codex", OLD, 40, 40, 7),
        ]);
        assert!(!by_hand(&held, NOW, &enter));
        // The same with an interactive shell started for one command.
        let once = chain(&[("sudo", "sudo id", 10, 60, 40, 7), ("bash", "bash -ic x", 50, 40, 40, 7)]);
        assert!(!by_hand(&once, NOW, &enter));
        // In the background: sudo id &
        let mut behind = chain(&[("sudo", "sudo id", 10, 60, 40, 7), ("bash", "bash", OLD, 40, 40, 7)]);
        assert!(by_hand(&behind, NOW, &enter));
        behind[0].front = 40;
        assert!(!by_hand(&behind, NOW, &enter));
    }

    #[test]
    fn what_claude_code_in_t3_code_runs_is_not_by_hand() {
        let everything = [press(Key::Enter, 40), press(Key::Click, 30)];
        let mut l = chain(&[
            ("sudo", "sudo -n true", 10, 90, 90, 0),
            ("bash", "/bin/bash -c eval", 20, 90, 90, 0),
            ("claude", "/home/budi/.local/bin/claude --verbose", OLD, 80, 80, 0),
            ("t3code", "/opt/T3 Code (Beta)/t3code -e x", OLD, 10, 10, 0),
            ("gnome-shell", "gnome-shell", OLD, 5, 5, 0),
            ("systemd", "systemd --user", OLD, 1, 1, 0),
        ]);
        assert!(!by_hand(&l, NOW, &everything));
        assert_eq!(who(&l), "Claude Code in T3 Code");
        l[0].name = "pkexec".into();
        assert!(!by_hand(&l, NOW, &everything));
        // Straight from the agent, without a shell between.
        l.remove(1);
        assert!(!by_hand(&l, NOW, &everything));
        l.remove(1);
        assert!(!by_hand(&l, NOW, &everything));
        assert_eq!(who(&l), "T3 Code");
    }

    #[test]
    fn a_click_in_an_app_is_by_hand() {
        let mut l = chain(&[
            ("bitwarden-app", "/snap/bitwarden/185/bitwarden-app", OLD, 27, 27, 0),
            ("systemd", "systemd --user", OLD, 1, 1, 0),
        ]);
        l[0].unit = "snap.bitwarden.bitwarden-23cc3fd8.scope".into();
        assert!(by_hand(&l, NOW, &[press(Key::Click, 400)]));
        assert!(by_hand(&l, NOW, &[press(Key::Enter, 400)]));
        // It asks on its own, for example after the laptop was away for a while.
        assert!(!by_hand(&l, NOW, &[press(Key::Click, 8000)]));
        assert!(!by_hand(&l, NOW, &[press(Key::Touch, 100)]));
        // Opened a moment ago, and it asks as soon as it is ready.
        l[0].started = NOW - ms(5000);
        assert!(by_hand(&l, NOW, &[press(Key::Click, 5400)]));
        assert_eq!(who(&l), "bitwarden-app");
        // Started at login, nobody touched anything.
        assert!(!by_hand(&l, NOW, &[]));
        // Opened through the session bus.
        l[0].unit = "dbus.service".into();
        assert!(by_hand(&l, NOW, &[press(Key::Click, 5400)]));
        // An app that runs pkexec, like Sapa's own.
        let mut p = chain(&[
            ("pkexec", "pkexec /usr/bin/sapa helper", 10, 27, 27, 0),
            ("python3", "/usr/bin/python3 /usr/bin/sapa-setup", OLD, 27, 27, 0),
            ("gnome-shell", "gnome-shell", OLD, 5, 5, 0),
        ]);
        assert!(by_hand(&p, NOW, &[press(Key::Click, 200)]));
        // Its wrapper script may be a shell, a shell in between may not.
        p.insert(2, Process { name: "sh".into(), ..p[1].clone() });
        assert!(by_hand(&p, NOW, &[press(Key::Click, 200)]));
        p.insert(1, Process { name: "bash".into(), ..p[1].clone() });
        assert!(!by_hand(&p, NOW, &[press(Key::Click, 200)]));
    }

    #[test]
    fn timers_and_services_are_not_by_hand() {
        let mut l = chain(&[
            ("pkexec", "pkexec true", 10, 27, 27, 0),
            ("python3", "/usr/bin/python3 /home/budi/backup.py", OLD, 27, 27, 0),
            ("systemd", "systemd --user", OLD, 1, 1, 0),
        ]);
        l.iter_mut().for_each(|p| p.unit = "backup.service".into());
        assert!(!by_hand(&l, NOW, &[press(Key::Click, 200)]));
        assert_eq!(who(&l), "backup.service");
        assert!(!by_hand(&l[2..], NOW, &[press(Key::Click, 200)]));
        assert!(!by_hand(&[], NOW, &[press(Key::Click, 200)]));
    }

    #[test]
    fn names_the_script_or_the_program() {
        let l = chain(&[
            ("sudo", "sudo true", 10, 45, 40, 7),
            ("bash", "/bin/bash ./deploy.sh --now", 50, 45, 40, 7),
            ("bash", "bash", OLD, 40, 40, 7),
            ("t3code", "t3code", OLD, 30, 30, 0),
        ]);
        assert_eq!(who(&l), "deploy.sh in T3 Code");
        assert_eq!(who(&l[..3]), "deploy.sh");
        let make = chain(&[
            ("sudo", "sudo true", 1, 4, 4, 7),
            ("sh", "sh -c x", 1, 4, 4, 7),
            ("make", "make install", 9, 4, 4, 7),
        ]);
        assert_eq!(who(&make), "make");
        let gemini = chain(&[("sudo", "sudo true", 1, 4, 4, 7), ("node", "node /usr/bin/gemini", 1, 4, 4, 7)]);
        assert_eq!(who(&gemini), "Gemini CLI");
        assert_eq!(who(&[]), "A program");
    }

    #[test]
    fn shows_the_whole_command_and_nothing_hidden() {
        let p =
            |a: &[&str]| command(&Process { args: a.iter().map(|s| s.to_string()).collect(), ..Process::default() });
        assert_eq!(p(&["sudo", "-n", "apt", "install", "./a b.deb"]), "sudo -n apt install './a b.deb'");
        assert_eq!(p(&["sudo", "sh", "-c", "echo 'x'\nrm y"]), "sudo sh -c 'echo '\\''x'\\''\nrm y'");
        assert_eq!(p(&["sudo", "a\u{202e}b\x1b[2K"]), r"sudo 'a\u{202e}b\u{1b}[2K'");
        assert!(plain(&"x".repeat(50), 20).ends_with("\n[30 more characters are not shown]"));
    }

    #[test]
    fn a_slide_needs_a_real_device() {
        assert!(moved(&[press(Key::Click, 600)], NOW, ms(500)));
        assert!(moved(&[press(Key::Touch, 600)], NOW, ms(500)));
        assert!(!moved(&[press(Key::Click, 3000)], NOW, ms(500)));
        assert!(!moved(&[press(Key::Enter, 100)], NOW, ms(500)));
        assert!(!moved(&[press(Key::Click, 60_000)], NOW, ms(90_000)));
    }

    #[test]
    fn reads_real_processes() {
        let l = line(std::process::id() as i32);
        assert!(l.len() > 1 && l[0].alive() && l[0].uid == crate::sys::euid());
        assert_eq!(l[0].parent, l[1].pid);
        assert!(!Process { started: ms(1), ..l[0].clone() }.alive());
        let odd = Process::parse(5, "5 (a) b (c) S 1 2 3 4 6 0 0 0 0 0 0 0 0 0 0 0 0 0 700 0").unwrap();
        assert_eq!((odd.name.as_str(), odd.parent, odd.front, odd.started), ("a) b (c", 1, 6, ms(7000)));
    }
}
