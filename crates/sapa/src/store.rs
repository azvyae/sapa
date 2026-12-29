//! Settings, the saved camera and enrolled faces on disk.

use crate::camera::Profile;
use crate::vision::{similarity, Embedding, DIM};
use anyhow::{ensure, Context, Result};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

const CONFIG: &str = "/etc/sapa/config.json";
const CAMERA: &str = "/etc/sapa/camera.json";
const FACES: &str = "/var/lib/sapa/faces";
pub const VAULT: &str = "/var/lib/sapa/vault";
pub const MODELS: &str = "/usr/share/sapa/models";

pub fn models_dir() -> PathBuf {
    // Only honoured outside setuid and service contexts, for development.
    match std::env::var_os("SAPA_MODELS") {
        Some(d) if crate::sys::euid() != 0 || cfg!(debug_assertions) => d.into(),
        _ => MODELS.into(),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Strictness {
    Relaxed,
    #[default]
    Balanced,
    Strict,
}

impl Strictness {
    /// Minimum cosine similarity. Measured false accepts per comparison on LFW
    /// (single channel, 87 million pairs): 0.50 = 8e-6, 0.58 = 1e-6, 0.65 = 7e-7.
    pub fn threshold(self) -> f32 {
        match self {
            Self::Relaxed => 0.50,
            Self::Balanced => 0.58,
            Self::Strict => 0.65,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "SavedConfig")]
pub struct Config {
    pub strictness: Strictness,
    /// Login screen and lock screen.
    pub login: bool,
    /// Administrator rights: sudo, and the password dialogs of desktop apps.
    pub admin: bool,
    /// Whether AI agents and scripts may ask for those rights, in a window.
    pub programs: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self { strictness: Strictness::Balanced, login: true, admin: true, programs: true }
    }
}

/// Also reads version 0.1, which had one switch for sudo and one for apps. Either of them
/// gives a program full rights, so if one was off, both stay off.
#[derive(Deserialize)]
struct SavedConfig {
    #[serde(default)]
    strictness: Strictness,
    login: Option<bool>,
    admin: Option<bool>,
    programs: Option<bool>,
    sudo: Option<bool>,
    apps: Option<bool>,
}

impl From<SavedConfig> for Config {
    fn from(s: SavedConfig) -> Self {
        let old = s.sudo.unwrap_or(true) && s.apps.unwrap_or(true);
        Self {
            strictness: s.strictness,
            login: s.login.unwrap_or(true),
            admin: s.admin.unwrap_or(old),
            programs: s.programs.unwrap_or(true),
        }
    }
}

/// One enrolment session, e.g. with or without glasses.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Look {
    pub label: String,
    /// Seconds since 1970.
    pub created: u64,
    pub samples: Vec<Embedding>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Faces {
    pub user: String,
    pub looks: Vec<Look>,
}

impl Faces {
    pub fn best_match(&self, e: &[f32]) -> f32 {
        self.looks.iter().flat_map(|l| &l.samples).map(|s| similarity(s, e)).fold(-1.0, f32::max)
    }
}

/// Replaces a file in one step, so a power cut leaves either the old or the new version.
pub fn write_atomic(path: &Path, data: &[u8], mode: u32) -> Result<()> {
    let dir = path.parent().context("path has no parent")?;
    let tmp = dir.join(format!(".{}.new", path.file_name().unwrap_or_default().to_string_lossy()));
    let _ = fs::remove_file(&tmp);
    let mut f = fs::OpenOptions::new().write(true).create_new(true).mode(mode).open(&tmp)?;
    f.write_all(data)?;
    f.sync_all()?;
    fs::rename(&tmp, path)?;
    fs::File::open(dir)?.sync_all()?;
    Ok(())
}

/// Creates a directory with exactly this mode, whatever umask the caller passed on.
fn dir(path: &str, mode: u32) -> Result<()> {
    fs::create_dir_all(path)?;
    fs::set_permissions(path, fs::Permissions::from_mode(mode))?;
    Ok(())
}

pub fn private_dir(path: &str) -> Result<()> {
    dir("/var/lib/sapa", 0o700)?;
    dir(path, 0o700)
}

/// Reads a file only if nobody but root, or whoever runs this, could have written it.
fn load<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    let mut f = match fs::File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e).with_context(|| format!("read {}", path.display())),
    };
    let m = f.metadata()?;
    ensure!(
        [0, crate::sys::euid()].contains(&m.uid()) && m.mode() & 0o022 == 0,
        "{} could have been changed by others",
        path.display()
    );
    let mut b = Vec::new();
    f.read_to_end(&mut b)?;
    Ok(Some(serde_json::from_slice(&b).with_context(|| format!("{} is damaged", path.display()))?))
}

/// The settings. If they cannot be trusted, every switch counts as off.
pub fn config() -> Config {
    load(Path::new(CONFIG)).map(Option::unwrap_or_default).unwrap_or_else(|e| {
        eprintln!("settings: {e:#}");
        Config { login: false, admin: false, programs: false, ..Config::default() }
    })
}

pub fn save_config(c: &Config) -> Result<()> {
    dir("/etc/sapa", 0o755)?;
    write_atomic(Path::new(CONFIG), &serde_json::to_vec_pretty(c)?, 0o644)
}

pub fn camera() -> Result<Option<Profile>> {
    load(Path::new(CAMERA))
}

pub fn save_camera(p: &Profile) -> Result<()> {
    dir("/etc/sapa", 0o755)?;
    write_atomic(Path::new(CAMERA), &serde_json::to_vec_pretty(p)?, 0o644)
}

fn faces_path(uid: u32) -> PathBuf {
    Path::new(FACES).join(format!("{uid}.json"))
}

/// Scales a stored sample to length 1. Anything longer would match every face.
fn usable(s: &mut Embedding) -> bool {
    let norm = s.iter().map(|x| x * x).sum::<f32>().sqrt();
    if s.len() != DIM || !norm.is_finite() || norm < 0.5 {
        return false;
    }
    s.iter_mut().for_each(|x| *x /= norm);
    true
}

/// Enrolled faces, only if they belong to this very user name and match the model.
pub fn faces(uid: u32, user: &str) -> Result<Option<Faces>> {
    let f: Option<Faces> = load(&faces_path(uid))?;
    Ok(f.filter(|f| f.user == user)
        .map(|mut f| {
            f.looks.iter_mut().for_each(|l| l.samples.retain_mut(usable));
            f.looks.retain(|l| !l.samples.is_empty());
            f
        })
        .filter(|f| !f.looks.is_empty()))
}

pub fn save_faces(uid: u32, f: &Faces) -> Result<()> {
    private_dir(FACES)?;
    write_atomic(&faces_path(uid), &serde_json::to_vec(f)?, 0o600)
}

pub fn delete_faces(uid: u32) -> Result<()> {
    match fs::remove_file(faces_path(uid)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_from_version_0_1_keep_what_was_off() {
        let c = |t: &str| serde_json::from_str::<Config>(t).unwrap();
        assert_eq!(c(r#"{"later":1}"#), Config::default());
        assert!(c(r#"{"sudo":true,"apps":true}"#).admin);
        assert!(!c(r#"{"sudo":false,"apps":true}"#).admin && !c(r#"{"sudo":true,"apps":false}"#).admin);
        assert!(!c(r#"{"login":false}"#).login);
        let off = Config { admin: false, ..Config::default() };
        assert_eq!(c(&serde_json::to_string(&off).unwrap()), off);
    }

    #[test]
    fn files_others_can_write_are_not_believed() {
        let p = std::env::temp_dir().join(format!("sapa-perm-{}", std::process::id()));
        fs::write(&p, "{}").unwrap();
        let mode = |m| fs::set_permissions(&p, fs::Permissions::from_mode(m)).unwrap();
        mode(0o644);
        assert!(load::<Config>(&p).unwrap().is_some());
        for m in [0o666, 0o664, 0o646] {
            mode(m);
            assert!(load::<Config>(&p).is_err(), "{m:o}");
        }
        fs::remove_file(&p).unwrap();
    }

    #[test]
    fn oversized_samples_cannot_match_everyone() {
        let mut big = vec![0.0; DIM];
        big[3] = 1e6;
        assert!(usable(&mut big) && big[3] == 1.0);
        for mut bad in [vec![0.0; DIM], vec![f32::NAN; DIM], vec![f32::INFINITY; DIM], vec![1.0; 3]] {
            assert!(!usable(&mut bad));
        }
    }

    #[test]
    fn atomic_write_sets_mode_and_replaces() {
        let d = std::env::temp_dir().join(format!("sapa-test-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let p = d.join("x.json");
        write_atomic(&p, b"one", 0o600).unwrap();
        write_atomic(&p, b"two", 0o600).unwrap();
        assert_eq!(fs::read(&p).unwrap(), b"two");
        assert_eq!(fs::metadata(&p).unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(fs::read_dir(&d).unwrap().count(), 1);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn best_match_looks_through_all_looks() {
        let unit = |i: usize| (0..DIM).map(|n| (n == i) as u8 as f32).collect::<Vec<_>>();
        let look = |i| Look { label: String::new(), created: 0, samples: vec![unit(i)] };
        let f = Faces { user: "a".into(), looks: vec![look(0), look(5)] };
        assert_eq!(f.best_match(&unit(5)), 1.0);
        assert_eq!(f.best_match(&unit(9)), 0.0);
    }
}
