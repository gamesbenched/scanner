//! The only website this program sends to or opens.

/// Set `GAMESBENCHED_URL` while compiling to build a scanner for another address, such as a
/// test site.
pub const BASE_URL: &str = match option_env!("GAMESBENCHED_URL") {
    Some(url) => url,
    None if cfg!(debug_assertions) => "https://gamesbenched.test",
    None => "https://gamesbenched.com",
};

const _: () = {
    let url = BASE_URL.as_bytes();

    assert!(
        cfg!(debug_assertions) || starts_with(url, b"https://"),
        "release builds need an https:// address"
    );
    assert!(
        !url.is_empty() && url[url.len() - 1] != b'/',
        "the address must not be empty or end with a slash"
    );
};

const fn starts_with(value: &[u8], start: &[u8]) -> bool {
    let mut index = 0;

    while index < start.len() {
        if index >= value.len() || value[index] != start[index] {
            return false;
        }
        index += 1;
    }

    true
}

const MAX_TOKEN_LENGTH: usize = 128;

/// The address for sending a scan.
pub fn scans_url(base_url: &str) -> String {
    format!("{base_url}/scans")
}

/// The page for a sent scan, or `None` if the token has anything but letters and digits. That
/// way a reply can never make the program open another address.
pub fn scan_page_url(base_url: &str, token: &str) -> Option<String> {
    let is_valid = (1..=MAX_TOKEN_LENGTH).contains(&token.len())
        && token.bytes().all(|byte| byte.is_ascii_alphanumeric());

    is_valid.then(|| format!("{}/{token}", scans_url(base_url)))
}

/// The address without `https://`, to show in the interface.
pub fn host() -> &'static str {
    BASE_URL
        .split_once("://")
        .map_or(BASE_URL, |(_, host)| host)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "https://example.test";

    #[test]
    fn opens_the_page_of_a_valid_token() {
        assert_eq!(
            scan_page_url(BASE, "aB3dE5").as_deref(),
            Some("https://example.test/scans/aB3dE5")
        );
    }

    #[test]
    fn refuses_tokens_with_other_characters() {
        for token in [
            "",
            "../admin",
            "abc/def",
            "abc?x=1",
            "abc#x",
            "abc def",
            "abc\n",
            "@evil.example",
            "%2e%2e",
            "tökén",
        ] {
            assert_eq!(scan_page_url(BASE, token), None, "{token:?}");
        }
    }

    #[test]
    fn refuses_very_long_tokens() {
        assert!(scan_page_url(BASE, &"a".repeat(MAX_TOKEN_LENGTH)).is_some());
        assert!(scan_page_url(BASE, &"a".repeat(MAX_TOKEN_LENGTH + 1)).is_none());
    }
}
