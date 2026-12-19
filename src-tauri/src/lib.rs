mod fingerprint;
mod hardware;
mod memory;
mod scan;
mod site;
mod upload;

use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::Serialize;
use tauri::{State, async_runtime};

use hardware::Scan;
use upload::SendError;

/// Kept on this side, so the interface can only send what the scan found.
#[derive(Default)]
struct Session(Mutex<Progress>);

#[derive(Default)]
struct Progress {
    scan: Option<Scan>,
    /// The page of this scan, once it was sent.
    page_url: Option<String>,
}

impl Session {
    fn lock(&self) -> MutexGuard<'_, Progress> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Serialize)]
struct About {
    version: &'static str,
    host: &'static str,
    is_sample: bool,
}

#[tauri::command]
fn about() -> About {
    About {
        version: env!("CARGO_PKG_VERSION"),
        host: site::host(),
        is_sample: scan::IS_SAMPLE,
    }
}

/// Reads the hardware and shows it. Nothing is sent.
#[tauri::command]
async fn scan_hardware(session: State<'_, Session>) -> Result<Scan, String> {
    let scan = async_runtime::spawn_blocking(|| Scan::from_raw(scan::read()?))
        .await
        .map_err(|_| "Reading the hardware stopped unexpectedly.".to_owned())??;

    *session.lock() = Progress {
        scan: Some(scan.clone()),
        page_url: None,
    };

    Ok(scan)
}

/// Sends the scan and opens its page. A scan that was already sent is only opened again.
#[tauri::command]
async fn continue_in_browser(session: State<'_, Session>) -> Result<(), SendError> {
    let (scan, page_url) = {
        let progress = session.lock();
        (progress.scan.clone(), progress.page_url.clone())
    };

    let page_url = match page_url {
        Some(page_url) => page_url,
        None => {
            let scan = scan.ok_or(SendError::NoScan)?;
            let page_url =
                async_runtime::spawn_blocking(move || upload::send(site::BASE_URL, &scan))
                    .await
                    .map_err(|_| SendError::Unavailable)??;
            session.lock().page_url = Some(page_url.clone());

            page_url
        }
    };

    open::that_detached(page_url).map_err(|_| SendError::Browser)
}

pub fn run() {
    tauri::Builder::default()
        .manage(Session::default())
        .invoke_handler(tauri::generate_handler![
            about,
            scan_hardware,
            continue_in_browser
        ])
        .run(tauri::generate_context!())
        .expect("the window could not be opened");
}
