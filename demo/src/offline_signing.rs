//! Offline signing: read a PCZT (ZIP 374). A PCZT is the file for a transaction that moves between
//! roles.
//!
//! The demo parses the PCZT bytes and lists each Global field with its state and, for a public
//! field, its value. The function runs in the browser and keeps no copy of the PCZT bytes: it has
//! no storage and no network call.

use wasm_bindgen::prelude::*;

/// The largest number of PCZT bytes that the demo reads.
pub(crate) const MAX_PCZT_BYTES: usize = 1 << 20;

/// The Global fields of one PCZT. `names`, `states` and `values` are parallel lists, one row for
/// each field. The field `tx_modifiable` has four rows, one for each flag. Their names are
/// `transparent_inputs_modifiable`, `transparent_outputs_modifiable`, `has_sighash_single` and
/// `shielded_modifiable`. A state is `present` or `absent`. A row of an absent field has an empty
/// value.
#[wasm_bindgen(getter_with_clone)]
pub struct PcztReading {
    pub encoding_version: u32,
    pub names: Vec<String>,
    pub states: Vec<String>,
    pub values: Vec<String>,
}

/// Reads the Global fields of the PCZT bytes in `bytes`.
#[wasm_bindgen]
pub fn read_pczt(bytes: &[u8]) -> Result<PcztReading, JsError> {
    read(bytes).map_err(|error| JsError::new(&error))
}

fn read(bytes: &[u8]) -> Result<PcztReading, String> {
    if bytes.len() > MAX_PCZT_BYTES {
        return Err("The PCZT bytes are too large. The demo reads up to 1 MiB.".into());
    }
    if bytes.is_empty() {
        return Err("The PCZT bytes are empty. Give the bytes of a PCZT.".into());
    }
    let pczt = pczt::parse(bytes).map_err(|error| match error {
        pczt::ParseError::TooShort => "The PCZT bytes are too short.".to_string(),
        pczt::ParseError::NotPczt => "The PCZT header is incorrect.".to_string(),
        pczt::ParseError::UnknownVersion(version) => {
            format!("This PCZT has encoding version {version}. The demo reads encoding versions 1 and 2.")
        }
        pczt::ParseError::Invalid(_) | pczt::ParseError::MissingRequiredField(_) => {
            "The PCZT bytes are incomplete or invalid.".to_string()
        }
    })?;
    // The parse accepted the header, so bytes 4 to 8 hold the version.
    let encoding_version = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    let global = pczt.global();
    let mut rows = Rows::default();
    rows.present("tx_version", global.tx_version().to_string());
    rows.present("version_group_id", format!("{:#010x}", global.version_group_id()));
    rows.present("consensus_branch_id", format!("{:#010x}", global.consensus_branch_id()));
    match global.fallback_lock_time() {
        Some(time) => rows.present("fallback_lock_time", time.to_string()),
        None => rows.absent("fallback_lock_time"),
    }
    rows.present("expiry_height", global.expiry_height().to_string());
    rows.present("coin_type", global.coin_type().to_string());
    rows.present("transparent_inputs_modifiable", global.inputs_modifiable().to_string());
    rows.present("transparent_outputs_modifiable", global.outputs_modifiable().to_string());
    rows.present("has_sighash_single", global.has_sighash_single().to_string());
    rows.present("shielded_modifiable", global.shielded_modifiable().to_string());
    // The demo shows the keys of the proprietary entries. The values stay private.
    if global.proprietary().is_empty() {
        rows.absent("proprietary");
    } else {
        let keys: Vec<&str> = global.proprietary().keys().map(String::as_str).collect();
        rows.present("proprietary", keys.join(", "));
    }
    Ok(PcztReading { encoding_version, names: rows.names, states: rows.states, values: rows.values })
}

#[derive(Default)]
struct Rows {
    names: Vec<String>,
    states: Vec<String>,
    values: Vec<String>,
}

impl Rows {
    fn present(&mut self, name: &str, value: String) {
        self.names.push(name.into());
        self.states.push("present".into());
        self.values.push(value);
    }

    fn absent(&mut self, name: &str) {
        self.names.push(name.into());
        self.states.push("absent".into());
        self.values.push(String::new());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pczt::roles::{creator::Creator, updater::Updater};
    use zcash_protocol::consensus::BranchId;

    fn branch(id: BranchId) -> u32 {
        u32::from(id)
    }

    /// A v5 PCZT from the Creator: Testnet, no lock time.
    fn creator_bytes() -> Vec<u8> {
        Creator::new(branch(BranchId::Nu5), 2_000_000, 1, Some([0; 32]), Some([0; 32]))
            .unwrap()
            .build()
            .unwrap()
            .serialize()
            .unwrap()
    }

    fn row<'a>(reading: &'a PcztReading, name: &str) -> (&'a str, &'a str) {
        let i = reading.names.iter().position(|n| n == name).unwrap_or_else(|| panic!("no row {name}"));
        (&reading.states[i], &reading.values[i])
    }

    #[test]
    fn global_fields_of_a_creator_pczt() {
        let reading = read(&creator_bytes()).unwrap();
        assert_eq!(reading.encoding_version, 1);
        assert_eq!(row(&reading, "tx_version"), ("present", "5"));
        assert_eq!(row(&reading, "version_group_id"), ("present", "0x26a7270a"));
        assert_eq!(row(&reading, "consensus_branch_id"), ("present", "0xc2d6d0b4"));
        assert_eq!(row(&reading, "fallback_lock_time"), ("absent", ""));
        assert_eq!(row(&reading, "expiry_height"), ("present", "2000000"));
        assert_eq!(row(&reading, "coin_type"), ("present", "1"));
        assert_eq!(row(&reading, "transparent_inputs_modifiable"), ("present", "true"));
        assert_eq!(row(&reading, "transparent_outputs_modifiable"), ("present", "true"));
        assert_eq!(row(&reading, "has_sighash_single"), ("present", "false"));
        assert_eq!(row(&reading, "shielded_modifiable"), ("present", "true"));
        assert_eq!(row(&reading, "proprietary"), ("absent", ""));
    }

    #[test]
    fn lock_time_and_proprietary_keys_show_and_values_do_not() {
        let creator = Creator::new(branch(BranchId::Nu6_3), 7, 133, None, None)
            .unwrap()
            .with_fallback_lock_time(99)
            .build()
            .unwrap();
        let pczt = Updater::new(creator)
            .update_global_with(|mut global| {
                global.set_proprietary("b.key".into(), b"secret-value".to_vec());
                global.set_proprietary("a.key".into(), vec![1, 2, 3]);
            })
            .finish();
        let bytes = pczt.serialize().unwrap();
        let reading = read(&bytes).unwrap();
        assert_eq!(reading.encoding_version, 2);
        assert_eq!(row(&reading, "tx_version"), ("present", "6"));
        assert_eq!(row(&reading, "version_group_id"), ("present", "0xd884b698"));
        assert_eq!(row(&reading, "consensus_branch_id"), ("present", "0x37a5165b"));
        assert_eq!(row(&reading, "fallback_lock_time"), ("present", "99"));
        assert_eq!(row(&reading, "coin_type"), ("present", "133"));
        assert_eq!(row(&reading, "proprietary"), ("present", "a.key, b.key"));
        assert!(!reading.values.iter().any(|v| v.contains("secret-value")));
    }

    /// The bytes of `pczt` with `flags` as the value of tx_modifiable.
    ///
    /// No public role of the crate can clear these flags without a large feature set. The bytes
    /// use the postcard encoding: the Global fields come first, in field order, and tx_modifiable
    /// is a single byte after the six fields before it. Each of these has a varint length that the
    /// function computes from the values that the crate gives. The function checks the byte that
    /// it replaces, so a wrong offset fails the test.
    fn with_flags(bytes: &[u8], flags: u8) -> Vec<u8> {
        fn varint_len(value: u32) -> usize {
            match value {
                0..=0x7f => 1,
                0x80..=0x3fff => 2,
                0x4000..=0x1f_ffff => 3,
                0x20_0000..=0x0fff_ffff => 4,
                _ => 5,
            }
        }
        let pczt = pczt::parse(bytes).unwrap();
        let global = pczt.global();
        let lock_time = global.fallback_lock_time().map_or(1, |time| 1 + varint_len(time));
        let offset = 8
            + varint_len(*global.tx_version())
            + varint_len(*global.version_group_id())
            + varint_len(*global.consensus_branch_id())
            + lock_time
            + varint_len(*global.expiry_height())
            + varint_len(*global.coin_type());
        let old = (u8::from(global.inputs_modifiable()))
            | (u8::from(global.outputs_modifiable()) << 1)
            | (u8::from(global.has_sighash_single()) << 2)
            | (u8::from(global.shielded_modifiable()) << 7);
        assert_eq!(bytes[offset], old, "the offset of tx_modifiable is wrong");
        let mut changed = bytes.to_vec();
        changed[offset] = flags;
        changed
    }

    fn flag_rows(reading: &PcztReading) -> [&str; 4] {
        [
            row(reading, "transparent_inputs_modifiable").1,
            row(reading, "transparent_outputs_modifiable").1,
            row(reading, "has_sighash_single").1,
            row(reading, "shielded_modifiable").1,
        ]
    }

    #[test]
    fn each_flag_has_its_own_row() {
        let v6 = Updater::new(
            Creator::new(branch(BranchId::Nu6_3), 7, 1, None, None).unwrap().build().unwrap(),
        )
        .finish()
        .serialize()
        .unwrap();
        for bytes in [creator_bytes(), v6] {
            // inputs and has_sighash_single set; outputs and shielded clear
            let reading = read(&with_flags(&bytes, 0b0000_0101)).unwrap();
            assert_eq!(flag_rows(&reading), ["true", "false", "true", "false"]);
            // outputs and shielded set; inputs and has_sighash_single clear
            let reading = read(&with_flags(&bytes, 0b1000_0010)).unwrap();
            assert_eq!(flag_rows(&reading), ["false", "true", "false", "true"]);
            // all clear
            let reading = read(&with_flags(&bytes, 0)).unwrap();
            assert_eq!(flag_rows(&reading), ["false", "false", "false", "false"]);
        }
    }

    #[test]
    fn empty_bytes_are_an_error() {
        assert_eq!(read(&[]).err().unwrap(), "The PCZT bytes are empty. Give the bytes of a PCZT.");
    }

    #[test]
    fn short_bytes_are_an_error() {
        assert_eq!(
            read(b"PCZT\x01").err().unwrap(),
            "The PCZT bytes are too short."
        );
    }

    #[test]
    fn wrong_magic_is_an_error() {
        let mut bytes = creator_bytes();
        bytes[0] = b'X';
        assert_eq!(
            read(&bytes).err().unwrap(),
            "The PCZT header is incorrect."
        );
    }

    #[test]
    fn unknown_version_is_an_error() {
        let mut bytes = creator_bytes();
        bytes[4..8].copy_from_slice(&3u32.to_le_bytes());
        assert_eq!(
            read(&bytes).err().unwrap(),
            "This PCZT has encoding version 3. The demo reads encoding versions 1 and 2."
        );
    }

    #[test]
    fn truncated_file_is_an_error() {
        let bytes = creator_bytes();
        for cut in [9, bytes.len() / 2, bytes.len() - 1] {
            assert_eq!(
                read(&bytes[..cut]).err().unwrap(),
                "The PCZT bytes are incomplete or invalid.",
                "cut at {cut}"
            );
        }
    }

    #[test]
    fn pczt_bytes_over_the_cap_are_refused() {
        let mut bytes = creator_bytes();
        bytes.resize(MAX_PCZT_BYTES + 1, 0);
        assert_eq!(read(&bytes).err().unwrap(), "The PCZT bytes are too large. The demo reads up to 1 MiB.");
        bytes.truncate(MAX_PCZT_BYTES);
        assert!(read(&bytes).is_ok(), "PCZT bytes of exactly the cap are read");
    }
}
