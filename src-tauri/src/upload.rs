//! Sends a scan to the website.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use ureq::{
    Agent,
    http::Response,
    tls::{RootCerts, TlsConfig, TlsProvider},
};

use crate::{hardware::Scan, site};

const TIMEOUT: Duration = Duration::from_secs(20);
const USER_AGENT: &str = concat!("gamesbenched-scanner/", env!("CARGO_PKG_VERSION"));

/// Why a scan could not be sent. The interface has a message for each.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SendError {
    /// The website could not be reached.
    Offline,
    /// Too many scans in a short time.
    RateLimited,
    /// The website no longer accepts this version's data format.
    Outdated,
    /// The website did not accept the scan.
    Rejected,
    /// The website replied with something else.
    Unavailable,
    /// The scan was sent, but no browser could be opened.
    Browser,
    /// There is no scan to send.
    NoScan,
}

#[derive(Deserialize)]
struct Created {
    token: String,
}

#[derive(Deserialize)]
struct Invalid {
    errors: serde_json::Map<String, serde_json::Value>,
}

/// Sends the scan and returns the address of its page.
pub fn send(base_url: &str, scan: &Scan) -> Result<String, SendError> {
    let mut response = agent()
        .post(site::scans_url(base_url))
        .header("Accept", "application/json")
        .send_json(scan)
        .map_err(|_| SendError::Offline)?;

    match response.status().as_u16() {
        201 => json::<Created>(&mut response)
            .and_then(|created| site::scan_page_url(base_url, &created.token))
            .ok_or(SendError::Unavailable),
        422 => Err(match json::<Invalid>(&mut response) {
            Some(invalid) if invalid.errors.contains_key("schema") => SendError::Outdated,
            _ => SendError::Rejected,
        }),
        429 => Err(SendError::RateLimited),
        _ => Err(SendError::Unavailable),
    }
}

fn agent() -> Agent {
    Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .http_status_as_error(false)
        // A scan only goes to the compiled-in address, never to wherever that points next.
        .max_redirects(0)
        .max_redirects_will_error(false)
        .user_agent(USER_AGENT)
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .new_agent()
}

fn json<T: serde::de::DeserializeOwned>(response: &mut Response<ureq::Body>) -> Option<T> {
    response
        .body_mut()
        .with_config()
        .limit(64 * 1024)
        .read_json()
        .ok()
}

#[cfg(test)]
mod tests {
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread::{self, JoinHandle},
    };

    use super::*;
    use crate::scan;

    /// Answers one request and returns what was received.
    fn serve(status: &str, body: &str) -> (String, JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        let reply = format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );

        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut received = Vec::new();
            let mut buffer = [0; 4096];

            while !is_complete(&received) {
                let length = stream.read(&mut buffer).unwrap();
                assert_ne!(length, 0, "the request ended early");
                received.extend_from_slice(&buffer[..length]);
            }
            stream.write_all(reply.as_bytes()).unwrap();

            String::from_utf8(received).unwrap()
        });

        (base_url, server)
    }

    fn is_complete(received: &[u8]) -> bool {
        let text = String::from_utf8_lossy(received);
        let Some((head, body)) = text.split_once("\r\n\r\n") else {
            return false;
        };
        let length = head.lines().find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("content-length")
                .then(|| value.trim().parse::<usize>().unwrap())
        });

        match length {
            Some(length) => body.len() >= length,
            None => body.ends_with("0\r\n\r\n"),
        }
    }

    fn sample() -> Scan {
        Scan::from_raw(scan::sample::read().unwrap()).unwrap()
    }

    fn reply_to(status: &str, body: &str) -> Result<String, SendError> {
        let (base_url, server) = serve(status, body);
        let result = send(&base_url, &sample());
        server.join().unwrap();

        result.map(|url| url.replace(&base_url, ""))
    }

    #[test]
    fn sends_the_scan_as_json_and_returns_its_page() {
        let (base_url, server) = serve("201 Created", r#"{"token":"abc123"}"#);
        let scan = sample();

        assert_eq!(
            send(&base_url, &scan),
            Ok(format!("{base_url}/scans/abc123"))
        );

        let request = server.join().unwrap();
        let (head, body) = request.split_once("\r\n\r\n").unwrap();
        let head = head.to_lowercase();

        assert!(head.starts_with("post /scans http/1.1"));
        assert!(head.contains("accept: application/json"));
        assert!(head.contains("content-type: application/json"));
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(body).unwrap(),
            serde_json::to_value(&scan).unwrap()
        );
    }

    #[test]
    fn explains_why_a_scan_was_not_accepted() {
        assert_eq!(
            reply_to(
                "422 Unprocessable Content",
                r#"{"message":"","errors":{"schema":["Too old."]}}"#
            ),
            Err(SendError::Outdated)
        );
        assert_eq!(
            reply_to(
                "422 Unprocessable Content",
                r#"{"message":"","errors":{"cpu.name":["Required."]}}"#
            ),
            Err(SendError::Rejected)
        );
        assert_eq!(
            reply_to("429 Too Many Requests", "{}"),
            Err(SendError::RateLimited)
        );
        assert_eq!(
            reply_to("500 Internal Server Error", "{}"),
            Err(SendError::Unavailable)
        );
    }

    #[test]
    fn refuses_a_reply_with_an_unsafe_token() {
        assert_eq!(
            reply_to("201 Created", r#"{"token":"../../evil"}"#),
            Err(SendError::Unavailable)
        );
    }

    #[test]
    fn does_not_follow_redirects() {
        assert_eq!(
            reply_to("302 Found\r\nLocation: http://127.0.0.1:9/", "{}"),
            Err(SendError::Unavailable)
        );
    }

    #[test]
    fn reports_an_unreachable_website() {
        // Port 9 is never listening here, so the connection is refused at once.
        assert_eq!(
            send("http://127.0.0.1:9", &sample()),
            Err(SendError::Offline)
        );
    }
}
