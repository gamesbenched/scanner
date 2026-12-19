# Gamesbenched Scanner

A small program for Windows 10 and 11 that reads the parts in your PC, so [Gamesbenched](https://gamesbenched.com) can check them against your build.

1. The program tells you what it reads. Click **Scan**.
2. It shows the parts it found. Nothing has been sent yet.
3. Click **Continue in browser**. The parts are sent to Gamesbenched, and a page opens where you log in and confirm your build.

The program never asks for your password and does not need administrator rights.

## Download

Get the newest version from the [releases page](../../releases/latest):

- **portable.exe** runs without installing anything.
- **setup.exe** installs the program for your Windows user only. Use it if the portable one says that WebView2 is missing. The installer downloads WebView2 from Microsoft.

The program is not signed yet, so Windows may warn about an unknown publisher. If Smart App Control is turned on, Windows may block it completely. To check that your download is the file built here, compare its hash with `SHA256SUMS.txt` from the same release:

```powershell
Get-FileHash .\Gamesbenched-Scanner-1.0.0-portable.exe
```

## What it reads and sends

| Part | Sent | Read from |
|---|---|---|
| Processor | Name | `Win32_Processor` |
| Graphics cards | Name, vendor ID, device ID, subsystem ID, memory size | DXGI |
| Motherboard | Manufacturer, product name | `Win32_BaseBoard` |
| Memory modules | Size, type, speed, configured speed, manufacturer, part number | `Win32_PhysicalMemory` |
| Anonymous PC ID | A SHA-256 hash, see below | `Win32_ComputerSystemProduct`, `Win32_BaseBoard` |
| This program | Its version and the version of the data format | |

Like any program that connects to a website, it also shows your IP address to Gamesbenched.

**Anonymous PC ID.** The program reads the system UUID and the motherboard serial number, and turns them into a hash on your PC. The UUID and serial themselves are never sent. The hash is the same every time, so Gamesbenched can see that two scans came from the same PC. Many boards only have placeholders such as "Default string". Those are left out, and if neither value is real, no ID is sent.

**Never read:** your PC name, Windows username, files, drives and power supply.

"Show exactly what will be sent" in the program shows the complete data before you send it. It looks like this:

```json
{
  "schema": 1,
  "scanner_version": "1.0.0",
  "cpu": { "name": "AMD Ryzen 7 7700X 8-Core Processor" },
  "gpus": [
    { "name": "NVIDIA GeForce RTX 5080", "vendor_id": 4318, "device_id": 11266, "subsystem_id": 0, "vram_mb": 16303 }
  ],
  "motherboard": { "manufacturer": "Micro-Star International Co., Ltd.", "product": "MAG B650 TOMAHAWK WIFI (MS-7D75)" },
  "rams": [
    { "capacity_gb": 16, "type": "DDR5", "speed": 6000, "configured_speed": 6000, "manufacturer": "G Skill", "part_number": "F5-6000J3636F16G" }
  ],
  "fingerprint": "64 lowercase hex characters, or null"
}
```

It is sent once, to `https://gamesbenched.com/scans`. The program then opens `https://gamesbenched.com/scans/…` in your default browser. The program itself contacts and opens no other address. Its window is drawn by WebView2, a part of Windows made by Microsoft, which may make connections of its own.

## Development

You need [Node.js](https://nodejs.org) and [Rust](https://rustup.rs), plus the [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your system.

```bash
npm install
npm run tauri dev
```

On macOS and Linux the program uses sample data, so you can work on the interface there. The scanning code only runs on Windows.

Debug builds use `https://gamesbenched.test`, and release builds use `https://gamesbenched.com`. Set `GAMESBENCHED_URL` while compiling to use another address. Release builds only accept `https://`.

Run the tests and checks:

```bash
npm run build
cd src-tauri
cargo test
cargo clippy --all-targets -- -D warnings
```

| File | Contents |
|---|---|
| `src-tauri/src/scan/windows.rs` | Everything that is read from Windows |
| `src-tauri/src/hardware.rs` | The data that is sent |
| `src-tauri/src/fingerprint.rs` | The anonymous PC ID |
| `src-tauri/src/upload.rs`, `site.rs` | Sending, and the only address that is used |
| `src/` | The interface |

### Release

1. Change `version` in `src-tauri/Cargo.toml`, run `cargo check` there to update `Cargo.lock`, and commit both.
2. Push a tag with the same version, such as `v1.0.0`. GitHub Actions tests and builds it, then drafts a release.
3. Test the drafted files on a real PC, then publish the draft.

To try a version against a test site, run the **Build** workflow by hand and enter the address. The files are attached to that run and are never released.
