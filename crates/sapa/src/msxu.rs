//! The Windows Hello emitter control.
//!
//! Microsoft's extensions to USB Video Class 1.5 define extension unit
//! `0f3f95dc-2632-4c4e-92c9-a04782f43bc8`. Its selector 6,
//! `MSXU_CONTROL_FACE_AUTHENTICATION`, switches an infrared stream between
//! general use and face authentication. This is the only control Sapa writes:
//! guessing at vendor controls has erased camera firmware on real laptops.
//!
//! Spec: <https://learn.microsoft.com/windows-hardware/drivers/stream/uvc-extensions-1-5>

use crate::usb::Node;
use crate::v4l2::Device;
use anyhow::{bail, Context, Result};

/// GUID in USB byte order.
pub const MSXU_GUID: [u8; 16] =
    [0xdc, 0x95, 0x3f, 0x0f, 0x32, 0x26, 0x4e, 0x4c, 0x92, 0xc9, 0xa0, 0x47, 0x82, 0xf4, 0x3b, 0xc8];
pub const FACE_AUTH: u8 = 6;

/// D0: face authentication off, camera in general use.
pub const MODE_OFF: u8 = 0b001;
/// D1: the emitter lights every other frame.
pub const MODE_ALTERNATING: u8 = 0b010;
/// D2: the camera subtracts ambient light itself.
pub const MODE_SUBTRACTED: u8 = 0b100;

const SET_CUR: u8 = 0x01;
const GET_CUR: u8 = 0x81;
const GET_MAX: u8 = 0x83;
const GET_LEN: u8 = 0x85;
const GET_INFO: u8 = 0x86;

/// One streaming interface listed in the control, with its mode bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub interface: u8,
    pub modes: u8,
}

/// Decodes a payload: a count, then per entry one interface byte and seven flag bytes.
pub fn parse(b: &[u8]) -> Option<Vec<Entry>> {
    let n = *b.first()? as usize;
    if n == 0 || b.len() < 1 + n * 8 {
        return None;
    }
    Some((0..n).map(|i| Entry { interface: b[1 + i * 8], modes: b[2 + i * 8] }).collect())
}

/// Encodes a request that puts one streaming interface into one mode.
pub fn build(interface: u8, mode: u8, len: usize) -> Vec<u8> {
    let mut b = vec![0; len.max(9)];
    b[0] = 1;
    b[1] = interface;
    b[2] = mode;
    b
}

/// The control as found on a specific camera.
#[derive(Clone, Debug)]
pub struct Control {
    pub unit: u8,
    pub len: usize,
    pub entries: Vec<Entry>,
}

impl Control {
    /// Locates the control from the USB descriptor. Only documented read requests are sent.
    pub fn find(node: &Node, dev: &Device) -> Option<Self> {
        let unit = node.units.iter().find(|u| u.guid == MSXU_GUID && u.selectors.contains(&FACE_AUTH))?.unit;
        Self::read(unit, dev).ok()
    }

    fn read(unit: u8, dev: &Device) -> Result<Self> {
        let mut info = [0u8; 1];
        dev.xu_query(unit, FACE_AUTH, GET_INFO, &mut info).context("GET_INFO")?;
        if info[0] & 0b11 != 0b11 {
            bail!("the control is not writable");
        }
        let mut len = [0u8; 2];
        dev.xu_query(unit, FACE_AUTH, GET_LEN, &mut len).context("GET_LEN")?;
        let len = u16::from_le_bytes(len) as usize;
        if !(9..=256).contains(&len) {
            bail!("unexpected control length {len}");
        }
        let mut max = vec![0u8; len];
        dev.xu_query(unit, FACE_AUTH, GET_MAX, &mut max).context("GET_MAX")?;
        let entries = parse(&max).context("no streaming interface listed")?;
        Ok(Self { unit, len, entries })
    }

    /// Writes a mode, but only one the camera itself advertises.
    pub fn set(&self, dev: &Device, mode: u8) -> Result<()> {
        let mut wrote = false;
        for e in self.entries.iter().filter(|e| e.modes & mode != 0) {
            dev.xu_query(self.unit, FACE_AUTH, SET_CUR, &mut build(e.interface, mode, self.len))
                .context("switch the infrared light")?;
            wrote = true;
        }
        if !wrote {
            bail!("the camera does not offer this infrared mode");
        }
        Ok(())
    }

    pub fn current(&self, dev: &Device) -> Option<Vec<u8>> {
        let mut b = vec![0u8; self.len];
        dev.xu_query(self.unit, FACE_AUTH, GET_CUR, &mut b).ok()?;
        Some(b)
    }

    /// Modes worth trying, best first.
    pub fn modes(&self) -> Vec<u8> {
        let all = self.entries.iter().fold(0, |a, e| a | e.modes);
        [MODE_ALTERNATING, MODE_SUBTRACTED, MODE_OFF].into_iter().filter(|m| all & m != 0).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_example_in_the_microsoft_spec() {
        let mut max = vec![2, 0x03, 0x03, 0, 0, 0, 0, 0, 0, 0x0b, 0x02];
        max.resize(17, 0);
        let e = parse(&max).unwrap();
        assert_eq!(e, [Entry { interface: 3, modes: 3 }, Entry { interface: 0x0b, modes: 2 }]);
        assert_eq!(build(3, MODE_ALTERNATING, 9), [1, 3, 2, 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn rejects_empty_and_short_payloads() {
        assert!(parse(&[]).is_none());
        assert!(parse(&[0; 9]).is_none());
        assert!(parse(&[2, 3, 3, 0, 0, 0, 0, 0, 0]).is_none());
    }

    #[test]
    fn tries_only_advertised_modes() {
        let c = |modes| Control { unit: 4, len: 9, entries: vec![Entry { interface: 3, modes }] };
        assert_eq!(c(3).modes(), [MODE_ALTERNATING, MODE_OFF]);
        assert_eq!(c(4).modes(), [MODE_SUBTRACTED]);
    }
}
