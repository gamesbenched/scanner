//! Memory values as defined by the DMTF SMBIOS specification (DSP0134 3.9.0, section 7.18).

/// Name for an SMBIOS memory type (table 77). Types that are not PC memory have no name here.
pub fn type_name(smbios_type: u32) -> Option<&'static str> {
    match smbios_type {
        0x12 => Some("DDR"),
        0x13 => Some("DDR2"),
        0x18 => Some("DDR3"),
        0x1A => Some("DDR4"),
        0x1B => Some("LPDDR"),
        0x1C => Some("LPDDR2"),
        0x1D => Some("LPDDR3"),
        0x1E => Some("LPDDR4"),
        0x22 => Some("DDR5"),
        0x23 => Some("LPDDR5"),
        _ => None,
    }
}

/// Some boards list their firmware chips (ROM, flash and EPROM types) next to the memory.
pub fn is_firmware_chip(smbios_type: u32) -> bool {
    matches!(smbios_type, 0x08..=0x0C)
}

/// 0 means unknown, and FFFFh means the value is stored in a field Windows does not report.
pub fn known_speed(speed: u32) -> Option<u32> {
    (speed != 0 && speed < 0xFFFF).then_some(speed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_memory_types_from_the_specification() {
        assert_eq!(type_name(24), Some("DDR3"));
        assert_eq!(type_name(26), Some("DDR4"));
        assert_eq!(type_name(30), Some("LPDDR4"));
        assert_eq!(type_name(34), Some("DDR5"));
        assert_eq!(type_name(35), Some("LPDDR5"));
    }

    #[test]
    fn other_types_have_no_name() {
        for smbios_type in [0, 1, 2, 9, 21, 22, 23, 31, 36, 255] {
            assert_eq!(type_name(smbios_type), None, "type {smbios_type}");
        }
    }

    #[test]
    fn unknown_speeds_are_dropped() {
        assert_eq!(known_speed(0), None);
        assert_eq!(known_speed(0xFFFF), None);
        assert_eq!(known_speed(6000), Some(6000));
    }
}
