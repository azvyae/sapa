//! Finds cameras through sysfs and reads their USB descriptors.
//!
//! `/dev/videoN` numbers depend on probe order and `/dev/v4l/by-id` gives the
//! colour and infrared halves of one camera the same name, so neither can
//! identify an infrared camera across reboots. USB IDs, the interface number
//! and the pixel format can.

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtensionUnit {
    pub interface: u8,
    pub unit: u8,
    pub guid: [u8; 16],
    pub selectors: Vec<u8>,
}

/// One `/dev/videoN` that belongs to a USB camera.
#[derive(Clone, Debug)]
pub struct Node {
    pub dev: PathBuf,
    pub name: String,
    pub vid: String,
    pub pid: String,
    pub serial: String,
    /// Physical position, e.g. `3-6`.
    pub port: String,
    /// VideoControl interface the node hangs off.
    pub interface: u8,
    /// Position among the nodes of the same interface.
    pub index: u32,
    pub units: Vec<ExtensionUnit>,
}

fn read(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_default().trim().to_string()
}

pub fn nodes() -> Vec<Node> {
    nodes_in(Path::new("/sys/class/video4linux"))
}

pub fn nodes_in(class: &Path) -> Vec<Node> {
    let mut out: Vec<Node> = fs::read_dir(class)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("video"))
        .filter_map(|e| node(&e.path()))
        .collect();
    out.sort_by(|a, b| (&a.port, a.interface, a.index).cmp(&(&b.port, b.interface, b.index)));
    out
}

fn node(sys: &Path) -> Option<Node> {
    let intf = fs::canonicalize(sys.join("device")).ok()?;
    let interface = u8::from_str_radix(&read(&intf.join("bInterfaceNumber")), 16).ok()?;
    let usb = intf.parent()?;
    let vid = read(&usb.join("idVendor"));
    if vid.is_empty() {
        return None;
    }
    let units = parse_units(&fs::read(usb.join("descriptors")).unwrap_or_default())
        .into_iter()
        .filter(|u| u.interface == interface)
        .collect();
    Some(Node {
        dev: Path::new("/dev").join(sys.file_name()?),
        name: read(&sys.join("name")),
        vid,
        pid: read(&usb.join("idProduct")),
        serial: read(&usb.join("serial")),
        port: usb.file_name()?.to_string_lossy().into_owned(),
        interface,
        index: read(&sys.join("index")).parse().unwrap_or(0),
        units,
    })
}

/// Extracts the extension units of every VideoControl interface.
pub fn parse_units(d: &[u8]) -> Vec<ExtensionUnit> {
    let mut out = Vec::new();
    let mut control: Option<u8> = None;
    let mut i = 0;
    while i + 2 <= d.len() {
        let len = d[i] as usize;
        let Some(b) = d.get(i..i + len).filter(|_| len >= 2) else { break };
        match b[1] {
            // Interface descriptor: class 14 (video), subclass 1 (control).
            4 if len >= 9 => control = (b[5] == 14 && b[6] == 1).then_some(b[2]),
            // Class-specific interface descriptor, subtype 6: extension unit.
            0x24 if len >= 24 && b[2] == 6 => {
                if let Some(interface) = control {
                    let pins = b[21] as usize;
                    if let Some(size) = b.get(22 + pins) {
                        let bits = b.get(23 + pins..23 + pins + *size as usize).unwrap_or(&[]);
                        let selectors = (0..bits.len() * 8)
                            .filter(|n| bits[n / 8] >> (n % 8) & 1 == 1)
                            .map(|n| n as u8 + 1)
                            .collect();
                        out.push(ExtensionUnit {
                            interface,
                            unit: b[3],
                            guid: b[4..20].try_into().unwrap(),
                            selectors,
                        });
                    }
                }
            }
            _ => {}
        }
        i += len;
    }
    out
}

/// The usual text form. USB stores the first three groups little-endian.
pub fn guid_text(g: &[u8; 16]) -> String {
    let hex = |r: &[usize]| r.iter().map(|i| format!("{:02x}", g[*i])).collect::<String>();
    [hex(&[3, 2, 1, 0]), hex(&[5, 4]), hex(&[7, 6]), hex(&[8, 9]), hex(&[10, 11, 12, 13, 14, 15])].join("-")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::msxu::MSXU_GUID;

    const YOGA: &[u8] = include_bytes!("../tests/fixtures/174f-181d.descriptors");

    #[test]
    fn finds_hello_unit_on_the_infrared_interface_only() {
        let units = parse_units(YOGA);
        let hello: Vec<_> = units.iter().filter(|u| u.guid == MSXU_GUID && u.selectors.contains(&6)).collect();
        assert_eq!(hello.len(), 1);
        assert_eq!((hello[0].interface, hello[0].unit), (2, 14));
        assert_eq!(hello[0].selectors, [2, 3, 6, 9]);
    }

    #[test]
    fn prints_guids_the_way_microsoft_does() {
        assert_eq!(guid_text(&MSXU_GUID), "0f3f95dc-2632-4c4e-92c9-a04782f43bc8");
    }

    #[test]
    fn survives_cut_and_corrupt_descriptors() {
        for n in 0..YOGA.len() {
            parse_units(&YOGA[..n]);
        }
        parse_units(&[0; 64]);
        parse_units(&[24, 0x24, 6]);
        parse_units(&[0xff; 300]);
    }
}
