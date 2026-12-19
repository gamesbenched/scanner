//! An anonymous ID for the PC. The values it is made from never leave this module unhashed.

use sha2::{Digest, Sha256};

/// Changing this changes every fingerprint, so scans could no longer be linked to earlier ones.
const PREFIX: &str = "gamesbenched-scanner:v1";

/// Values that board makers leave in place of a real ID, in lowercase letters and digits only.
const PLACEHOLDERS: [&str; 17] = [
    "0123456789",
    "123456789",
    "1234567890",
    "03000200040005000006000700080009",
    "baseboardserialnumber",
    "default",
    "defaultstring",
    "empty",
    "invalid",
    "na",
    "none",
    "notapplicable",
    "notavailable",
    "notspecified",
    "serialnumber",
    "systemserialnumber",
    "unknown",
];

/// Hashes the system UUID and motherboard serial. Many boards fill in only one of them, so a
/// placeholder is left out, and the result is `None` when neither identifies the PC.
pub fn fingerprint(system_uuid: Option<&str>, motherboard_serial: Option<&str>) -> Option<String> {
    let uuid = real_value(system_uuid);
    let serial = real_value(motherboard_serial);

    if uuid.is_none() && serial.is_none() {
        return None;
    }

    let source = format!(
        "{PREFIX}\n{}\n{}",
        uuid.unwrap_or_default(),
        serial.unwrap_or_default()
    );

    Some(
        Sha256::digest(source.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect(),
    )
}

fn real_value(value: Option<&str>) -> Option<String> {
    let value = value?.trim().to_lowercase();
    let compact: String = value.chars().filter(char::is_ascii_alphanumeric).collect();

    let is_one_character_repeated = compact
        .chars()
        .next()
        .is_none_or(|first| compact.chars().all(|c| c == first));
    let is_placeholder = is_one_character_repeated
        || compact.contains("tobefilled")
        || PLACEHOLDERS.contains(&compact.as_str());

    (!is_placeholder).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    const UUID: &str = "4C4C4544-0042-3510-8054-B7C04F4E4332";
    const SERIAL: &str = "07D7511_N21E123456";

    #[test]
    fn is_a_lowercase_sha256_hash() {
        let hash = fingerprint(Some(UUID), Some(SERIAL)).unwrap();

        assert_eq!(hash.len(), 64);
        assert!(hash.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')));
    }

    #[test]
    fn is_stable_and_differs_between_pcs() {
        let hash = fingerprint(Some(UUID), Some(SERIAL));

        assert_eq!(
            hash,
            fingerprint(Some(&format!(" {} ", UUID.to_lowercase())), Some(SERIAL))
        );
        assert_ne!(hash, fingerprint(Some(UUID), Some("07D7511_N21E123457")));
    }

    #[test]
    fn placeholders_are_not_used() {
        for uuid in [
            "00000000-0000-0000-0000-000000000000",
            "FFFFFFFF-FFFF-FFFF-FFFF-FFFFFFFFFFFF",
            "03000200-0400-0500-0006-000700080009",
            "",
        ] {
            for serial in [
                "Default string",
                "To be filled by O.E.M.",
                "To Be Filled By O.E.M",
                "System Serial Number",
                "Not Applicable",
                "None",
                "N/A",
                "0",
                "0000000000",
                "........",
                "   ",
            ] {
                assert_eq!(
                    fingerprint(Some(uuid), Some(serial)),
                    None,
                    "{uuid:?} and {serial:?}"
                );
            }
        }

        assert_eq!(fingerprint(None, None), None);
    }

    #[test]
    fn one_real_value_is_enough() {
        let only_uuid = fingerprint(Some(UUID), Some("Default string"));

        assert!(only_uuid.is_some());
        assert_eq!(only_uuid, fingerprint(Some(UUID), None));
        assert_ne!(only_uuid, fingerprint(None, Some(SERIAL)));
        assert!(fingerprint(None, Some(SERIAL)).is_some());
    }
}
