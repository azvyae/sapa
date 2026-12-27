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
    /// Bus position, e.g. `3-6`. Bus numbers can change between boots.
    pub port: String,
    /// Where it is plugged in: controller, bus speed and port chain. The same on every
    /// boot, and nothing a USB device can choose for itself.
    pub place: String,
    /// The firmware says this port is inside the case.
    pub fixed: bool,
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
    let root = usb.ancestors().find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("usb")))?;
    let port = usb.file_name()?.to_string_lossy().into_owned();
    Some(Node {
        dev: Path::new("/dev").join(sys.file_name()?),
        name: read(&sys.join("name")),
        vid,
        pid: read(&usb.join("idProduct")),
        serial: read(&usb.join("serial")),
        place: format!(
            "{}/{}/{}",
            root.parent()?.file_name()?.to_string_lossy(),
            read(&root.join("speed")),
            port.split_once('-')?.1
        ),
        fixed: read(&usb.join("removable")) == "fixed",
        port,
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
    fn a_place_outlives_new_bus_and_video_numbers() {
        let tmp = std::env::temp_dir().join(format!("sapa-usb-{}", std::process::id()));
        let boot = |name: &str, bus: &str, video: &str| {
            let usb = tmp.join(name).join(format!("0000:00:14.0/usb{bus}/{bus}-6"));
            let intf = usb.join(format!("{bus}-6:1.2"));
            fs::create_dir_all(&intf).unwrap();
            for (f, v) in [("idVendor", "174f"), ("idProduct", "181d"), ("serial", "0001"), ("removable", "fixed")] {
                fs::write(usb.join(f), format!("{v}\n")).unwrap();
            }
            fs::write(usb.parent().unwrap().join("speed"), "480\n").unwrap();
            fs::write(usb.join("descriptors"), YOGA).unwrap();
            fs::write(intf.join("bInterfaceNumber"), "02\n").unwrap();
            let class = tmp.join(name).join("class");
            fs::create_dir_all(class.join(video)).unwrap();
            fs::write(class.join(video).join("index"), "0\n").unwrap();
            std::os::unix::fs::symlink(&intf, class.join(video).join("device")).unwrap();
            nodes_in(&class).remove(0)
        };
        let (a, b) = (boot("a", "3", "video2"), boot("b", "1", "video7"));
        fs::remove_dir_all(&tmp).unwrap();
        assert_eq!(a.place, "0000:00:14.0/480/6");
        assert_eq!(a.place, b.place);
        assert!(a.fixed && a.port != b.port && a.dev != b.dev && a.units.len() == 4);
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
