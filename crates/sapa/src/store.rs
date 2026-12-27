//! Settings, the saved camera and enrolled faces on disk.

use crate::camera::Profile;
use crate::vision::{similarity, Embedding, DIM};
use anyhow::{Context, Result};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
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
#[serde(default)]
pub struct Config {
    pub strictness: Strictness,
    /// Login screen and lock screen.
    pub login: bool,
    /// sudo and su in a terminal.
    pub sudo: bool,
    /// Password dialogs of desktop apps: app installs, system settings.
    pub apps: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self { strictness: Strictness::Balanced, login: true, sudo: true, apps: true }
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

fn private_dir(path: &str) -> Result<()> {
    fs::create_dir_all(path)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    Ok(())
}

pub fn ensure_vault_dir() -> Result<()> {
    private_dir(VAULT)
}

fn load<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    match fs::read(path) {
        Ok(b) => Ok(Some(serde_json::from_slice(&b).with_context(|| format!("{} is damaged", path.display()))?)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| format!("read {}", path.display())),
    }
}

pub fn config() -> Config {
    load(Path::new(CONFIG)).ok().flatten().unwrap_or_default()
}

pub fn save_config(c: &Config) -> Result<()> {
    fs::create_dir_all("/etc/sapa")?;
    write_atomic(Path::new(CONFIG), &serde_json::to_vec_pretty(c)?, 0o644)
}

pub fn camera() -> Result<Option<Profile>> {
    load(Path::new(CAMERA))
}

pub fn save_camera(p: &Profile) -> Result<()> {
    fs::create_dir_all("/etc/sapa")?;
    write_atomic(Path::new(CAMERA), &serde_json::to_vec_pretty(p)?, 0o644)
}

fn faces_path(uid: u32) -> PathBuf {
    Path::new(FACES).join(format!("{uid}.json"))
}

/// Enrolled faces, only if they belong to this very user name and match the model.
pub fn faces(uid: u32, user: &str) -> Result<Option<Faces>> {
    let f: Option<Faces> = load(&faces_path(uid))?;
    Ok(f.filter(|f| f.user == user)
        .map(|mut f| {
            f.looks.iter_mut().for_each(|l| l.samples.retain(|s| s.len() == DIM));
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
    fn unknown_or_missing_settings_fall_back_to_defaults() {
        let c: Config = serde_json::from_str(r#"{"sudo":false,"later":1}"#).unwrap();
        assert!(!c.sudo && c.login && c.apps);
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
