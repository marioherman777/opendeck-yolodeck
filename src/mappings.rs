// Written with help from Anthropic Claude, tested on real hardware by a human.
// Based on opendeck-akp153 by Andrey Viktorov (GPL-3.0). Modified 2026-12-29.

use mirajazz::{
    device::DeviceQuery,
    types::{HidDeviceInfo, ImageFormat, ImageMirroring, ImageMode, ImageRotation},
};

// Must be unique between all plugins and match `DeviceNamespace` in manifest.json
pub const DEVICE_NAMESPACE: &str = "yd";

pub const ROW_COUNT: usize = 3;
pub const COL_COUNT: usize = 5;
pub const KEY_COUNT: usize = ROW_COUNT * COL_COUNT;
pub const ENCODER_COUNT: usize = 0;

pub const PROTOCOL_VERSION: usize = 1;
pub const DEVICE_NAME: &str = "YoloLiv YoloDeck";

pub const YOLODECK_VID: u16 = 0x5500;
pub const YOLODECK_PID: u16 = 0x1001;

pub const QUERIES: [DeviceQuery; 1] = [DeviceQuery::new(65440, 1, YOLODECK_VID, YOLODECK_PID)];

pub const IMAGE_FORMAT: ImageFormat = ImageFormat {
    mode: ImageMode::JPEG,
    size: (85, 85),
    rotation: ImageRotation::Rot0,
    mirror: ImageMirroring::Both,
};

#[derive(Debug, Clone)]
pub struct CandidateDevice {
    pub id: String,
    pub dev: HidDeviceInfo,
}
