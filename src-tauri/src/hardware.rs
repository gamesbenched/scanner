//! The scan as it is sent to the website.

use serde::Serialize;

use crate::{fingerprint::fingerprint, memory};

/// Version of the data format agreed with the website.
pub const SCHEMA: u32 = 1;

const MAX_GPUS: usize = 8;
const MAX_RAMS: usize = 16;
const MAX_TEXT_LENGTH: usize = 200;

const BYTES_PER_MB: u64 = 1024 * 1024;
const BYTES_PER_GB: u64 = 1024 * BYTES_PER_MB;

/// PCI vendor ID of Microsoft, whose adapters are software or remote displays.
const MICROSOFT_VENDOR_ID: u32 = 0x1414;

/// What the operating system reported, before any clean-up.
///
/// The system UUID and motherboard serial stay in here. Only their hash ends up in a [`Scan`].
#[derive(Default)]
pub struct RawHardware {
    pub cpu_name: Option<String>,
    pub gpus: Vec<RawGpu>,
    pub motherboard_manufacturer: Option<String>,
    pub motherboard_product: Option<String>,
    pub motherboard_serial: Option<String>,
    pub system_uuid: Option<String>,
    pub rams: Vec<RawRam>,
}

#[derive(Clone, Default)]
pub struct RawGpu {
    pub name: String,
    pub vendor_id: u32,
    pub device_id: u32,
    pub subsystem_id: u32,
    pub vram_bytes: u64,
    pub is_software: bool,
}

#[derive(Clone, Default)]
pub struct RawRam {
    pub capacity_bytes: Option<u64>,
    pub smbios_type: Option<u32>,
    pub speed: Option<u32>,
    pub configured_speed: Option<u32>,
    pub manufacturer: Option<String>,
    pub part_number: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Scan {
    pub schema: u32,
    pub scanner_version: String,
    pub cpu: Cpu,
    pub gpus: Vec<Gpu>,
    pub motherboard: Motherboard,
    pub rams: Vec<Ram>,
    pub fingerprint: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Cpu {
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Gpu {
    pub name: String,
    pub vendor_id: u32,
    pub device_id: u32,
    pub subsystem_id: u32,
    pub vram_mb: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Motherboard {
    pub manufacturer: String,
    pub product: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Ram {
    pub capacity_gb: u64,
    #[serde(rename = "type")]
    pub kind: Option<&'static str>,
    pub speed: Option<u32>,
    pub configured_speed: Option<u32>,
    pub manufacturer: Option<String>,
    pub part_number: Option<String>,
}

impl Scan {
    /// Turns what the system reported into a scan, or says which part is missing.
    pub fn from_raw(raw: RawHardware) -> Result<Self, String> {
        Ok(Self {
            schema: SCHEMA,
            scanner_version: env!("CARGO_PKG_VERSION").to_owned(),
            cpu: Cpu {
                name: text(raw.cpu_name).ok_or_else(|| missing("processor"))?,
            },
            gpus: gpus(raw.gpus)?,
            motherboard: Motherboard {
                manufacturer: text(raw.motherboard_manufacturer)
                    .ok_or_else(|| missing("motherboard manufacturer"))?,
                product: text(raw.motherboard_product)
                    .ok_or_else(|| missing("motherboard model"))?,
            },
            rams: rams(raw.rams)?,
            fingerprint: fingerprint(
                raw.system_uuid.as_deref(),
                raw.motherboard_serial.as_deref(),
            ),
        })
    }
}

/// Keeps one entry per graphics card. Windows can list the same card more than once.
fn gpus(raw: Vec<RawGpu>) -> Result<Vec<Gpu>, String> {
    let mut gpus: Vec<Gpu> = Vec::new();

    for adapter in raw {
        if adapter.is_software || adapter.vendor_id == MICROSOFT_VENDOR_ID {
            continue;
        }

        let Some(name) = text(Some(adapter.name)) else {
            continue;
        };

        let gpu = Gpu {
            name,
            vendor_id: adapter.vendor_id,
            device_id: adapter.device_id,
            subsystem_id: adapter.subsystem_id,
            vram_mb: adapter.vram_bytes / BYTES_PER_MB,
        };

        if !gpus.contains(&gpu) {
            gpus.push(gpu);
        }
    }

    match gpus.len() {
        0 => Err(missing("graphics card")),
        1..=MAX_GPUS => Ok(gpus),
        count => Err(too_many(count, "graphics cards", MAX_GPUS)),
    }
}

fn rams(raw: Vec<RawRam>) -> Result<Vec<Ram>, String> {
    let rams: Vec<Ram> = raw
        .into_iter()
        .filter(|module| !module.smbios_type.is_some_and(memory::is_firmware_chip))
        .filter_map(|module| {
            let capacity_gb = module.capacity_bytes? / BYTES_PER_GB;

            (capacity_gb > 0).then(|| Ram {
                capacity_gb,
                kind: module.smbios_type.and_then(memory::type_name),
                speed: module.speed.and_then(memory::known_speed),
                configured_speed: module.configured_speed.and_then(memory::known_speed),
                manufacturer: text(module.manufacturer),
                part_number: text(module.part_number),
            })
        })
        .collect();

    match rams.len() {
        0 => Err(missing("memory")),
        1..=MAX_RAMS => Ok(rams),
        count => Err(too_many(count, "memory modules", MAX_RAMS)),
    }
}

/// Trims a name and keeps it within the length the website accepts. Nothing else is changed.
fn text(value: Option<String>) -> Option<String> {
    let value: String = value?
        .trim_matches(|c: char| c.is_whitespace() || c == '\0')
        .chars()
        .take(MAX_TEXT_LENGTH)
        .collect();
    let value = value.trim_end();

    (!value.is_empty()).then(|| value.to_owned())
}

fn missing(part: &str) -> String {
    format!("Windows did not report your {part}.")
}

fn too_many(count: usize, parts: &str, limit: usize) -> String {
    format!("This PC has {count} {parts}. Gamesbenched supports up to {limit}.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn raw() -> RawHardware {
        RawHardware {
            cpu_name: Some("AMD Ryzen 7 7700X 8-Core Processor             ".into()),
            gpus: vec![RawGpu {
                name: "NVIDIA GeForce RTX 5080".into(),
                vendor_id: 4318,
                device_id: 11266,
                subsystem_id: 0,
                vram_bytes: 16303 * BYTES_PER_MB,
                is_software: false,
            }],
            motherboard_manufacturer: Some("Micro-Star International Co., Ltd.".into()),
            motherboard_product: Some("MAG B650 TOMAHAWK WIFI (MS-7D75)".into()),
            motherboard_serial: Some("07D7511_N21E123456".into()),
            system_uuid: Some("4C4C4544-0042-3510-8054-B7C04F4E4332".into()),
            rams: vec![RawRam {
                capacity_bytes: Some(16 * BYTES_PER_GB),
                smbios_type: Some(34),
                speed: Some(6000),
                configured_speed: Some(6000),
                manufacturer: Some("G Skill".into()),
                part_number: Some("F5-6000J3636F16G  ".into()),
            }],
        }
    }

    #[test]
    fn payload_matches_the_format_agreed_with_the_website() {
        let mut scan = Scan::from_raw(raw()).unwrap();
        let fingerprint = scan.fingerprint.take().unwrap();

        assert_eq!(fingerprint.len(), 64);
        assert_eq!(
            serde_json::to_value(scan).unwrap(),
            json!({
                "schema": 1,
                "scanner_version": env!("CARGO_PKG_VERSION"),
                "cpu": { "name": "AMD Ryzen 7 7700X 8-Core Processor" },
                "gpus": [{
                    "name": "NVIDIA GeForce RTX 5080",
                    "vendor_id": 4318,
                    "device_id": 11266,
                    "subsystem_id": 0,
                    "vram_mb": 16303
                }],
                "motherboard": {
                    "manufacturer": "Micro-Star International Co., Ltd.",
                    "product": "MAG B650 TOMAHAWK WIFI (MS-7D75)"
                },
                "rams": [{
                    "capacity_gb": 16,
                    "type": "DDR5",
                    "speed": 6000,
                    "configured_speed": 6000,
                    "manufacturer": "G Skill",
                    "part_number": "F5-6000J3636F16G"
                }],
                "fingerprint": null
            })
        );
    }

    #[test]
    fn payload_never_contains_the_raw_identifiers() {
        let payload = serde_json::to_string(&Scan::from_raw(raw()).unwrap())
            .unwrap()
            .to_lowercase();

        assert!(!payload.contains("07d7511_n21e123456"));
        assert!(!payload.contains("4c4c4544"));
    }

    #[test]
    fn unknown_memory_details_are_null() {
        let mut raw = raw();
        raw.rams = vec![RawRam {
            capacity_bytes: Some(8 * BYTES_PER_GB),
            smbios_type: Some(2),
            speed: Some(0),
            manufacturer: Some("   ".into()),
            ..RawRam::default()
        }];

        assert_eq!(
            serde_json::to_value(&Scan::from_raw(raw).unwrap().rams).unwrap(),
            json!([{
                "capacity_gb": 8,
                "type": null,
                "speed": null,
                "configured_speed": null,
                "manufacturer": null,
                "part_number": null
            }])
        );
    }

    #[test]
    fn skips_software_adapters_and_duplicates() {
        let mut raw = raw();
        let card = raw.gpus[0].clone();
        raw.gpus.push(card);
        raw.gpus.push(RawGpu {
            name: "Microsoft Basic Render Driver".into(),
            vendor_id: 0x1414,
            device_id: 0x8c,
            ..RawGpu::default()
        });
        raw.gpus.push(RawGpu {
            name: "Some Software Adapter".into(),
            is_software: true,
            ..RawGpu::default()
        });
        raw.gpus.push(RawGpu {
            name: "AMD Radeon(TM) Graphics".into(),
            vendor_id: 0x1002,
            ..RawGpu::default()
        });

        let names: Vec<String> = Scan::from_raw(raw)
            .unwrap()
            .gpus
            .into_iter()
            .map(|gpu| gpu.name)
            .collect();

        assert_eq!(
            names,
            ["NVIDIA GeForce RTX 5080", "AMD Radeon(TM) Graphics"]
        );
    }

    #[test]
    fn skips_empty_slots_and_firmware_chips() {
        let mut raw = raw();
        raw.rams.push(RawRam::default());
        raw.rams.push(RawRam {
            capacity_bytes: Some(2 * BYTES_PER_GB),
            smbios_type: Some(9),
            ..RawRam::default()
        });

        assert_eq!(Scan::from_raw(raw).unwrap().rams.len(), 1);
    }

    #[test]
    fn says_which_part_is_missing() {
        let mut without_cpu = raw();
        without_cpu.cpu_name = Some(" ".into());
        let mut without_gpu = raw();
        without_gpu.gpus.clear();
        let mut without_ram = raw();
        without_ram.rams.clear();

        assert!(
            Scan::from_raw(without_cpu)
                .unwrap_err()
                .contains("processor")
        );
        assert!(
            Scan::from_raw(without_gpu)
                .unwrap_err()
                .contains("graphics card")
        );
        assert!(Scan::from_raw(without_ram).unwrap_err().contains("memory"));
    }

    #[test]
    fn refuses_more_parts_than_the_website_accepts() {
        let mut raw = raw();
        let module = raw.rams[0].clone();
        raw.rams = vec![module; MAX_RAMS + 1];

        assert!(Scan::from_raw(raw).is_err());
    }

    #[test]
    fn long_names_are_cut_to_the_accepted_length() {
        let mut raw = raw();
        raw.cpu_name = Some("ü".repeat(300));

        assert_eq!(
            Scan::from_raw(raw).unwrap().cpu.name.chars().count(),
            MAX_TEXT_LENGTH
        );
    }
}
