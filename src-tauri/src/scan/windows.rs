use std::thread;

use serde::Deserialize;
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_ERROR_NOT_FOUND, IDXGIFactory1,
};
use wmi::WMIConnection;

use crate::hardware::{RawGpu, RawHardware, RawRam};

// WMI is asked for exactly the fields of these structs and nothing else.

#[derive(Deserialize)]
#[serde(rename = "Win32_Processor", rename_all = "PascalCase")]
struct Processor {
    name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename = "Win32_BaseBoard", rename_all = "PascalCase")]
struct BaseBoard {
    manufacturer: Option<String>,
    product: Option<String>,
    serial_number: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename = "Win32_ComputerSystemProduct")]
struct ComputerSystemProduct {
    #[serde(rename = "UUID")]
    uuid: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename = "Win32_PhysicalMemory", rename_all = "PascalCase")]
struct PhysicalMemory {
    capacity: Option<u64>,
    #[serde(rename = "SMBIOSMemoryType")]
    smbios_memory_type: Option<u32>,
    speed: Option<u32>,
    configured_clock_speed: Option<u32>,
    manufacturer: Option<String>,
    part_number: Option<String>,
}

/// Runs on its own thread, because Tauri's threads may have set up COM in a way WMI can't use.
pub fn read() -> Result<RawHardware, String> {
    thread::spawn(|| {
        let mut hardware =
            read_wmi().map_err(|error| format!("Windows could not list your parts ({error})."))?;
        hardware.gpus = read_gpus()
            .map_err(|error| format!("Windows could not list your graphics cards ({error})."))?;

        Ok(hardware)
    })
    .join()
    .map_err(|_| "Reading the hardware stopped unexpectedly.".to_owned())?
}

fn read_wmi() -> wmi::WMIResult<RawHardware> {
    let wmi = WMIConnection::new()?;

    let processor = wmi.query::<Processor>()?.into_iter().next();
    let board = wmi.query::<BaseBoard>()?.into_iter().next();
    // Only used for the fingerprint, so a scan can do without it.
    let system = wmi
        .query::<ComputerSystemProduct>()
        .unwrap_or_default()
        .into_iter()
        .next();
    let rams = wmi
        .query::<PhysicalMemory>()?
        .into_iter()
        .map(|module| RawRam {
            capacity_bytes: module.capacity,
            smbios_type: module.smbios_memory_type,
            speed: module.speed,
            configured_speed: module.configured_clock_speed,
            manufacturer: module.manufacturer,
            part_number: module.part_number,
        })
        .collect();

    let (motherboard_manufacturer, motherboard_product, motherboard_serial) = board
        .map(|board| (board.manufacturer, board.product, board.serial_number))
        .unwrap_or_default();

    Ok(RawHardware {
        cpu_name: processor.and_then(|processor| processor.name),
        gpus: Vec::new(),
        motherboard_manufacturer,
        motherboard_product,
        motherboard_serial,
        system_uuid: system.and_then(|system| system.uuid),
        rams,
    })
}

/// Uses DXGI because WMI can't report more than 4 GB of graphics memory.
fn read_gpus() -> windows::core::Result<Vec<RawGpu>> {
    let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1()? };
    let mut gpus = Vec::new();

    for index in 0.. {
        let adapter = match unsafe { factory.EnumAdapters1(index) } {
            Ok(adapter) => adapter,
            Err(error) if error.code() == DXGI_ERROR_NOT_FOUND => break,
            Err(error) => return Err(error),
        };
        let description = unsafe { adapter.GetDesc1()? };
        let name_length = description
            .Description
            .iter()
            .position(|&unit| unit == 0)
            .unwrap_or(description.Description.len());

        gpus.push(RawGpu {
            name: String::from_utf16_lossy(&description.Description[..name_length]),
            vendor_id: description.VendorId,
            device_id: description.DeviceId,
            subsystem_id: description.SubSysId,
            vram_bytes: description.DedicatedVideoMemory as u64,
            is_software: description.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0,
        });
    }

    Ok(gpus)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// GitHub's Windows machines have no real graphics card, so this checks that every query
    /// works, not that all parts are there.
    #[test]
    fn reads_the_hardware_of_this_pc() {
        let hardware = read().unwrap();

        assert!(hardware.cpu_name.is_some_and(|name| !name.is_empty()));
        assert!(hardware.motherboard_product.is_some());
        assert!(hardware.system_uuid.is_some());
    }
}
