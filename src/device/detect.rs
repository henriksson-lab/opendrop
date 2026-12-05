//! Hardware discovery and real-device placeholders.
//!
//! Discovery is intentionally separated from protocol implementation. It lets
//! the GUI identify attached hardware accurately without pretending that an
//! unsupported protocol is ready to measure samples.

use std::fs;
use std::path::{Path, PathBuf};

use crate::device::{DeviceError, DeviceInfo, Spectrometer};
use crate::measure::Spectrum;

const ND1000_VID: &str = "2457";
const ND1000_PID: &str = "1002";
const USB4000_PID: &str = "1022";
const LITE_PLUS_VID: &str = "1fc9";
const LITE_PLUS_PID: &str = "2103";

/// Known NanoDrop hardware found on the USB bus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedDevice {
    pub kind: DeviceKind,
    pub path: PathBuf,
    pub product: Option<String>,
    pub manufacturer: Option<String>,
    pub serial: Option<String>,
    pub tty: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceKind {
    Nd1000Usb2000,
    Usb4000,
    LitePlusCdc,
}

impl DeviceKind {
    fn model(&self) -> &'static str {
        match self {
            Self::Nd1000Usb2000 => "NanoDrop ND-1000 / USB2000",
            Self::Usb4000 => "NanoDrop / USB4000",
            Self::LitePlusCdc => "NanoDrop Lite Plus",
        }
    }

    fn transport(&self) -> &'static str {
        match self {
            Self::Nd1000Usb2000 | Self::Usb4000 => "raw USB protocol pending",
            Self::LitePlusCdc => "CDC ACM protocol pending",
        }
    }
}

pub fn detect_connected() -> Option<DetectedDevice> {
    detect_from_sysfs(Path::new("/sys/bus/usb/devices"))
}

fn detect_from_sysfs(root: &Path) -> Option<DetectedDevice> {
    let entries = fs::read_dir(root).ok()?;
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(vid) = read_usb_id(path.join("idVendor")) else {
            continue;
        };
        let Some(pid) = read_usb_id(path.join("idProduct")) else {
            continue;
        };
        let kind = match (vid.as_str(), pid.as_str()) {
            (ND1000_VID, ND1000_PID) => DeviceKind::Nd1000Usb2000,
            (ND1000_VID, USB4000_PID) => DeviceKind::Usb4000,
            (LITE_PLUS_VID, LITE_PLUS_PID) => DeviceKind::LitePlusCdc,
            _ => continue,
        };
        found.push(DetectedDevice {
            tty: find_tty(&path),
            product: read_trimmed(path.join("product")),
            manufacturer: read_trimmed(path.join("manufacturer")),
            serial: read_trimmed(path.join("serial")),
            kind,
            path,
        });
    }

    found.sort_by_key(|d| match d.kind {
        DeviceKind::LitePlusCdc => 0,
        DeviceKind::Nd1000Usb2000 => 1,
        DeviceKind::Usb4000 => 2,
    });
    found.into_iter().next()
}

fn read_trimmed(path: impl AsRef<Path>) -> Option<String> {
    let value = fs::read_to_string(path).ok()?;
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_string())
}

fn read_usb_id(path: impl AsRef<Path>) -> Option<String> {
    read_trimmed(path).map(|value| value.to_ascii_lowercase())
}

fn find_tty(device_path: &Path) -> Option<PathBuf> {
    find_tty_name(device_path).map(|name| PathBuf::from("/dev").join(name))
}

fn find_tty_name(path: &Path) -> Option<String> {
    let entries = fs::read_dir(path).ok()?;
    for entry in entries.flatten() {
        let child = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with("ttyACM") || name.starts_with("ttyUSB") {
            return Some(name.into_owned());
        }
        if child.is_dir() {
            if let Some(name) = find_tty_name(&child) {
                return Some(name);
            }
        }
    }
    None
}

/// Backend used when hardware is present but its command protocol is not
/// implemented yet.
pub struct UnsupportedSpectrometer {
    info: DeviceInfo,
    message: String,
}

impl UnsupportedSpectrometer {
    pub fn new(device: DetectedDevice) -> Self {
        let model = device
            .product
            .clone()
            .unwrap_or_else(|| device.kind.model().to_string());
        let serial = device
            .serial
            .unwrap_or_else(|| "serial unknown".to_string());
        let mut config = device.kind.transport().to_string();
        if let Some(tty) = device.tty {
            config.push_str(&format!(" on {}", tty.display()));
        }
        let message = format!(
            "{} detected, but {} is not implemented yet",
            model,
            device.kind.transport()
        );
        Self {
            info: DeviceInfo {
                model,
                serial,
                config,
            },
            message,
        }
    }
}

impl Spectrometer for UnsupportedSpectrometer {
    fn info(&self) -> DeviceInfo {
        self.info.clone()
    }

    fn has_blank(&self) -> bool {
        false
    }

    fn blank(&mut self) -> Result<(), DeviceError> {
        Err(DeviceError::Other(self.message.clone()))
    }

    fn verify_blank(&mut self) -> Result<Spectrum, DeviceError> {
        Err(DeviceError::Other(self.message.clone()))
    }

    fn measure(&mut self) -> Result<Spectrum, DeviceError> {
        Err(DeviceError::Other(self.message.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{create_dir_all, write};

    fn unique_tmp(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("tiselius-detect-{name}-{}", std::process::id()))
    }

    #[test]
    fn detects_lite_plus_cdc_device() {
        let root = unique_tmp("lite-plus");
        let dev = root.join("1-1");
        let tty = dev.join("1-1:1.1").join("tty").join("ttyACM0");
        create_dir_all(&tty).unwrap();
        write(dev.join("idVendor"), "1fc9\n").unwrap();
        write(dev.join("idProduct"), "2103\n").unwrap();
        write(dev.join("product"), "NanoDrop Lite Plus\n").unwrap();

        let detected = detect_from_sysfs(&root).unwrap();
        assert_eq!(detected.kind, DeviceKind::LitePlusCdc);
        assert_eq!(detected.product.as_deref(), Some("NanoDrop Lite Plus"));
        assert_eq!(detected.tty.as_deref(), Some(Path::new("/dev/ttyACM0")));
    }

    #[test]
    fn detects_nd1000_usb2000_device() {
        let root = unique_tmp("nd1000");
        let dev = root.join("2-1");
        create_dir_all(&dev).unwrap();
        write(dev.join("idVendor"), "2457\n").unwrap();
        write(dev.join("idProduct"), "1002\n").unwrap();

        let detected = detect_from_sysfs(&root).unwrap();
        assert_eq!(detected.kind, DeviceKind::Nd1000Usb2000);
    }
}
