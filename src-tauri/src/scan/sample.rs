use crate::hardware::{RawGpu, RawHardware, RawRam};

pub fn read() -> Result<RawHardware, String> {
    let module = RawRam {
        capacity_bytes: Some(16 * 1024 * 1024 * 1024),
        smbios_type: Some(34),
        speed: Some(6000),
        configured_speed: Some(6000),
        manufacturer: Some("G Skill".into()),
        part_number: Some("F5-6000J3636F16G".into()),
    };

    Ok(RawHardware {
        cpu_name: Some("AMD Ryzen 7 7700X 8-Core Processor".into()),
        gpus: vec![
            RawGpu {
                name: "NVIDIA GeForce RTX 5080".into(),
                vendor_id: 0x10DE,
                device_id: 0x2C02,
                subsystem_id: 0,
                vram_bytes: 16303 * 1024 * 1024,
                is_software: false,
            },
            RawGpu {
                name: "AMD Radeon(TM) Graphics".into(),
                vendor_id: 0x1002,
                device_id: 0x164E,
                subsystem_id: 0,
                vram_bytes: 512 * 1024 * 1024,
                is_software: false,
            },
        ],
        motherboard_manufacturer: Some("Micro-Star International Co., Ltd.".into()),
        motherboard_product: Some("MAG B650 TOMAHAWK WIFI (MS-7D75)".into()),
        motherboard_serial: Some("SAMPLE-SERIAL".into()),
        system_uuid: Some("12345678-1234-1234-1234-123456789abc".into()),
        rams: vec![module.clone(), module],
    })
}
