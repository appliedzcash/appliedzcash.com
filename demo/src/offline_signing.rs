//! Offline signing: read a PCZT (ZIP 374). A PCZT is the file for a transaction that moves between
//! roles.
//!
//! The demo parses the PCZT bytes and lists each field of Global with its state, its value, and
//! the roles that ZIP 374 names for it. The role table also covers the fields of the Orchard and
//! Ironwood bundles, for the rows that a later change adds.
//! The function runs in the browser and keeps no copy of the PCZT bytes: it has no storage and no
//! network call.

use std::collections::BTreeMap;

use wasm_bindgen::prelude::*;

/// The largest number of PCZT bytes that the demo reads.
pub(crate) const MAX_PCZT_BYTES: usize = 1 << 20;

/// The commit of zcash/zips whose ZIP 374 text the role table follows.
pub(crate) const ZIP_374_COMMIT: &str = "f61eb3e35802dfe8d71f73f20f6b200eb55d5596";

/// The pczt crate version whose fields the role table covers. A test compares it with Cargo.toml.
#[cfg(test)]
pub(crate) const PCZT_VERSION: &str = "=0.10.0";

const NO_ROLE: &str = "No role named in ZIP 374";

/// The roles that ZIP 374 names for one field, in the field's own text or in the section "Roles".
/// `sets` holds the roles that write the field, `clears` the roles that remove it, and `reads` the
/// roles that need it or check it. For the four flag bits of tx_modifiable, `sets` means that the
/// role sets the bit to true, and `clears` means that the role sets the bit to false. ZIP 374 does
/// not give the direction of a Constructor update of bit 2, so that row puts the Constructor in
/// both columns. An empty `clears` or `reads` means that the ZIP names no role. The Combiner merges
/// every field; `reads` names it only where its merge rules name the field. The table leaves out
/// the Verifier. ZIP 374 says that the Verifier is not a step in the transaction lifecycle, and
/// that anyone can run it to check that the fields agree.
struct Roles {
    field: &'static str,
    sets: &'static str,
    clears: &'static str,
    reads: &'static str,
    section: &'static str,
    note: &'static str,
}

const fn r(field: &'static str, sets: &'static str, clears: &'static str, reads: &'static str, section: &'static str, note: &'static str) -> Roles {
    Roles { field, sets, clears, reads, section, note }
}

const FLAG_CLEARS: &str = "Constructor, IO Finalizer, Signer, Combiner";

/// One row for each field. A field of an action has the prefix `actions.`. The Ironwood bundle
/// uses the same fields as the Orchard bundle (ZIP 374, `IronwoodBundle`).
const ROLES: &[Roles] = &[
    r("tx_version", "Creator", "", "Constructor, Combiner, Transaction Extractor", "Global", ""),
    r("version_group_id", "Creator", "", "Combiner, Transaction Extractor", "Global", ""),
    r("consensus_branch_id", "Creator", "", "Combiner, Transaction Extractor", "Global", ""),
    r("fallback_lock_time", "Creator", "", "Combiner", "Global", "If absent, the lock time is 0."),
    r("expiry_height", "Creator", "", "Combiner", "Global", ""),
    r("coin_type", "Creator", "", "Combiner", "Global", "Roles that encode network-specific information, for example derivation paths, should check against it."),
    r("transparent_inputs_modifiable", "Creator", FLAG_CLEARS, "Constructor, Combiner", "Global", "Bit 0 of tx_modifiable. The IO Finalizer clears it if there are shielded spends or outputs. A Signer clears it unless its signature uses SIGHASH_ANYONECANPAY."),
    r("transparent_outputs_modifiable", "Creator", FLAG_CLEARS, "Constructor, Combiner", "Global", "Bit 1 of tx_modifiable. The IO Finalizer clears it if there are shielded spends or outputs. A Signer clears it unless its signature uses SIGHASH_NONE."),
    r("has_sighash_single", "Constructor, Signer, Combiner", "Creator, Constructor", "Constructor, Combiner", "Global", "Bit 2 of tx_modifiable. The Creator sets it to false. A Signer sets it to true if its signature uses SIGHASH_SINGLE. The Combiner merges it towards true."),
    r("shielded_modifiable", "Creator", FLAG_CLEARS, "Constructor, Combiner", "Global", "Bit 7 of tx_modifiable. The IO Finalizer clears it if there are shielded spends or outputs. Every Signer clears it."),
    r("proprietary", NO_ROLE, "", "Combiner", "Proprietary Use fields", "For internal processes only."),
    r("actions", "Constructor", "", "Combiner, Transaction Extractor", "OrchardBundle", "An Updater, IO Finalizer, Signer, Combiner or Spend Finalizer modifies entries."),
    r("flags", "Creator", "", "Constructor, IO Finalizer, Combiner", "OrchardBundle", ""),
    r("value_sum", "Creator, Constructor", "", "IO Finalizer, Combiner, Transaction Extractor", "OrchardBundle", ""),
    r("anchor", "Creator, Updater", "", "Updater, Combiner, Constructor, Prover, Signer, Transaction Extractor", "OrchardBundle", "Transaction version 5: the Creator sets it, it does not change, and a Signer needs it. Transaction version 6: an Updater can set or replace it before proving."),
    r("note_version", "Creator", "", "Combiner", "OrchardBundle", "V2 for Orchard, V3 for Ironwood."),
    r("zkproof", "Prover", "Updater", "Transaction Extractor", "OrchardBundle", "Transaction version 6: it MUST be cleared if the anchor is replaced."),
    r("bsk", "IO Finalizer", "", "Combiner, Transaction Extractor", "OrchardBundle", ""),
    r("actions.cv_net", "Constructor", "", "IO Finalizer, Signer, Combiner, Transaction Extractor", "OrchardAction", ""),
    r("actions.spend", "Constructor", "", "", "OrchardAction", "The rows of its fields follow."),
    r("actions.output", "Constructor", "", "", "OrchardAction", "The rows of its fields follow."),
    r("actions.rcv", "Constructor", "Redactor", "IO Finalizer, Prover, Signer", "OrchardAction", ""),
    r("actions.spend.nullifier", "Constructor", "", "Combiner", "OrchardSpend", ""),
    r("actions.spend.rk", "Constructor", "", "Combiner, Transaction Extractor", "OrchardSpend", ""),
    r("actions.spend.spend_auth_sig", "Signer, IO Finalizer", "", "Transaction Extractor", "OrchardSpend", "The IO Finalizer signs the dummy spends."),
    r("actions.spend.recipient", "Constructor", "", "Prover, IO Finalizer", "OrchardSpend", ""),
    r("actions.spend.value", NO_ROLE, "Redactor", "Updater, Prover, Signer", "OrchardSpend", ""),
    r("actions.spend.rho", "Constructor", "", "Prover", "OrchardSpend", ""),
    r("actions.spend.rseed", "Constructor", "", "Prover", "OrchardSpend", ""),
    r("actions.spend.fvk", "Updater", "", "Prover", "OrchardSpend", ""),
    r("actions.spend.witness", "Constructor, Updater", "", "Updater, Prover", "OrchardSpend", "Transaction version 6: an Updater can add it after signing."),
    r("actions.spend.alpha", "Constructor", "Redactor", "Prover, Signer", "OrchardSpend", ""),
    r("actions.spend.zip32_derivation", "Updater", "", "", "OrchardSpend", "Key paths for signing spends."),
    r("actions.spend.dummy_sk", "Constructor", "IO Finalizer", "IO Finalizer, Signer", "OrchardSpend", "Signers MUST reject a PCZT that contains it."),
    r("actions.spend.proprietary", NO_ROLE, "", "Combiner", "Proprietary Use fields", "For internal processes only."),
    r("actions.output.cmx", "Constructor", "", "Combiner", "OrchardOutput", ""),
    r("actions.output.ephemeral_key", "Constructor", "", "Combiner", "OrchardOutput", ""),
    r("actions.output.enc_ciphertext", "Constructor", "", "Signer, Combiner", "OrchardOutput", ""),
    r("actions.output.out_ciphertext", "Constructor", "", "Signer, Combiner", "OrchardOutput", ""),
    r("actions.output.recipient", "Constructor", "", "Prover, IO Finalizer, Signer", "OrchardOutput", ""),
    r("actions.output.value", NO_ROLE, "", "Prover, Signer", "OrchardOutput", "ZIP 374 says that it can be dropped for Signers who do not need it."),
    r("actions.output.rseed", "Constructor", "", "Prover", "OrchardOutput", ""),
    r("actions.output.ock", NO_ROLE, "", "Signer", "OrchardOutput", "Absent if the Constructor used no OVK."),
    r("actions.output.zip32_derivation", NO_ROLE, "", "", "OrchardOutput", ""),
    r("actions.output.user_address", "Updater", "", "Signer", "OrchardOutput", "Signers MUST check that it contains the recipient."),
    r("actions.output.proprietary", NO_ROLE, "", "Combiner", "Proprietary Use fields", "For internal processes only."),
];

/// The fields of one PCZT. The lists are parallel, one row for each field. The field
/// `tx_modifiable` has four rows, one for each flag. A state is `present` or `absent`. The
/// columns `sets`, `clears`, `reads`, `sections` and `notes` come from the role table.
/// `zip_374_commit` is the zcash/zips commit whose ZIP 374 text the role columns follow.
#[wasm_bindgen(getter_with_clone)]
pub struct PcztReading {
    pub encoding_version: u32,
    pub zip_374_commit: String,
    pub names: Vec<String>,
    pub states: Vec<String>,
    pub values: Vec<String>,
    pub sets: Vec<String>,
    pub clears: Vec<String>,
    pub reads: Vec<String>,
    pub sections: Vec<String>,
    pub notes: Vec<String>,
}

/// Reads the fields of the PCZT bytes in `bytes`.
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
    rows.keys("proprietary", global.proprietary());
    let Rows { names, states, values, sets, clears, reads, sections, notes } = rows;
    let zip_374_commit = ZIP_374_COMMIT.to_string();
    Ok(PcztReading { encoding_version, zip_374_commit, names, states, values, sets, clears, reads, sections, notes })
}

#[derive(Default)]
struct Rows {
    names: Vec<String>,
    states: Vec<String>,
    values: Vec<String>,
    sets: Vec<String>,
    clears: Vec<String>,
    reads: Vec<String>,
    sections: Vec<String>,
    notes: Vec<String>,
}

impl Rows {
    fn push(&mut self, name: &str, state: &str, value: String) {
        let roles = ROLES.iter().find(|roles| roles.field == name);
        let column = |get: fn(&Roles) -> &'static str| roles.map_or("", get).to_string();
        self.sets.push(column(|roles| roles.sets));
        self.clears.push(column(|roles| roles.clears));
        self.reads.push(column(|roles| roles.reads));
        self.sections.push(column(|roles| roles.section));
        self.notes.push(column(|roles| roles.note));
        self.names.push(name.into());
        self.states.push(state.into());
        self.values.push(value);
    }

    fn present(&mut self, name: &str, value: String) {
        self.push(name, "present", value);
    }

    fn absent(&mut self, name: &str) {
        self.push(name, "absent", String::new());
    }

    fn add(&mut self, name: &str, value: Option<String>) {
        match value {
            Some(value) => self.present(name, value),
            None => self.absent(name),
        }
    }

    /// The demo shows the keys of the proprietary entries. The values stay private.
    fn keys(&mut self, name: &str, map: &BTreeMap<String, Vec<u8>>) {
        let keys: Vec<&str> = map.keys().map(String::as_str).collect();
        self.add(name, (!keys.is_empty()).then(|| keys.join(", ")));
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

    /// The orchard builder takes an RNG of rand_core 0.10. This wraps a seeded ChaCha20 RNG.
    struct TestRng(rand_chacha::ChaCha20Rng);

    impl rand_core_010::TryRng for TestRng {
        type Error = core::convert::Infallible;
        fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
            Ok(rand_core::RngCore::next_u32(&mut self.0))
        }
        fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
            Ok(rand_core::RngCore::next_u64(&mut self.0))
        }
        fn try_fill_bytes(&mut self, bytes: &mut [u8]) -> Result<(), Self::Error> {
            rand_core::RngCore::fill_bytes(&mut self.0, bytes);
            Ok(())
        }
    }

    /// A PCZT with one Orchard or Ironwood output to an address of a fixed key. The builder pads
    /// the bundle with a dummy spend, so the bundle has spend and output fields.
    fn shielded_bytes(ironwood: bool) -> Vec<u8> {
        use orchard::builder::{Builder, BundleType};
        use orchard::bundle::{BundleVersion, Flags};
        use orchard::keys::{FullViewingKey, Scope, SpendingKey};
        use orchard::{tree::Anchor, value::NoteValue};
        use rand_core::SeedableRng;
        use zcash_primitives::transaction::{builder::PcztParts, TxVersion};
        let (version, tx, id) = match ironwood {
            false => (BundleVersion::orchard_v2(), TxVersion::V5, BranchId::Nu6_2),
            true => (BundleVersion::ironwood_v3(), TxVersion::V6, BranchId::Nu6_3),
        };
        let fvk = FullViewingKey::from(&SpendingKey::from_bytes([7; 32]).unwrap());
        let mut builder = Builder::new(BundleType::DEFAULT, version, Flags::ENABLED, Anchor::empty_tree()).unwrap();
        let address = fvk.address_at(0u32, Scope::External);
        builder.add_output(Some(fvk.to_ovk(Scope::External)), address, NoteValue::from_raw(5000), [0; 512]).unwrap();
        let (bundle, _) = builder.build_for_pczt(TestRng(rand_chacha::ChaCha20Rng::seed_from_u64(1))).unwrap();
        let (orchard, ironwood) = if ironwood { (None, Some(bundle)) } else { (Some(bundle), None) };
        let parts = PcztParts {
            params: zcash_protocol::consensus::MainNetwork,
            version: tx,
            consensus_branch_id: id,
            lock_time: 0,
            expiry_height: 3_000_000.into(),
            transparent: None,
            sapling: None,
            orchard,
            ironwood,
        };
        Creator::build_from_parts(parts).unwrap().serialize().unwrap()
    }

    #[test]
    fn each_row_has_an_entry_in_the_role_table() {
        for bytes in [creator_bytes(), with_flags(&creator_bytes(), 0x87)] {
            let reading = read(&bytes).unwrap();
            for (name, sets) in reading.names.iter().zip(&reading.sets) {
                assert!(!sets.is_empty(), "{name} has no entry in the role table");
            }
        }
        let reading = read(&creator_bytes()).unwrap();
        let row = |name: &str| reading.names.iter().position(|n| n == name).unwrap();
        let i = row("tx_version");
        assert_eq!((reading.sets[i].as_str(), reading.reads[i].as_str()), ("Creator", "Constructor, Combiner, Transaction Extractor"));
        let i = row("has_sighash_single");
        assert_eq!((reading.sets[i].as_str(), reading.clears[i].as_str()), ("Constructor, Signer, Combiner", "Creator, Constructor"));
        assert_eq!(reading.sections[row("proprietary")], "Proprietary Use fields");
        for flag in ["transparent_inputs_modifiable", "transparent_outputs_modifiable", "has_sighash_single", "shielded_modifiable"] {
            assert_eq!(reading.reads[row(flag)], "Constructor, Combiner", "{flag}");
        }
        let cell = |field: &str| ROLES.iter().find(|roles| roles.field == field).unwrap().reads;
        assert_eq!(cell("anchor"), "Updater, Combiner, Constructor, Prover, Signer, Transaction Extractor");
        assert_eq!(cell("actions"), "Combiner, Transaction Extractor");
        assert_eq!(cell("value_sum"), "IO Finalizer, Combiner, Transaction Extractor");
        assert_eq!(cell("actions.cv_net"), "IO Finalizer, Signer, Combiner, Transaction Extractor");
        assert_eq!(cell("actions.spend.witness"), "Updater, Prover");
        assert_eq!(cell("actions.spend.value"), "Updater, Prover, Signer");
        assert_eq!(cell("actions.spend.proprietary"), "Combiner");
        assert_eq!(cell("actions.output.proprietary"), "Combiner");
    }

    /// The field names in the Debug text of `text`, each with the struct that holds it.
    fn debug_fields(text: &str) -> Vec<String> {
        let mut path: Vec<&str> = Vec::new();
        let mut fields = Vec::new();
        let tokens: Vec<&str> = text.split(|c: char| c.is_whitespace() || c == ',' || c == '(' || c == '[').filter(|t| !t.is_empty()).collect();
        for (i, token) in tokens.iter().enumerate() {
            if *token == "{" {
                path.push(tokens[i - 1]);
            } else if token.starts_with('}') {
                path.pop();
            } else if let Some(field) = token.strip_suffix(':') {
                let prefix = match path.last() {
                    Some(&"Action") => "actions.",
                    Some(&"Spend") => "actions.spend.",
                    Some(&"Output") => "actions.output.",
                    Some(&"Bundle") => "",
                    _ => continue,
                };
                fields.push(format!("{prefix}{field}"));
            }
        }
        fields
    }

    #[test]
    fn the_role_table_covers_each_field_of_the_pczt_crate() {
        let declarations: Vec<&str> = include_str!("../Cargo.toml").lines().filter(|line| line.starts_with("pczt =")).collect();
        assert_eq!(declarations.len(), 2, "{declarations:?}");
        for line in declarations {
            assert!(line.starts_with(&format!("pczt = {{ version = \"{PCZT_VERSION}\"")), "check the role table against the new pczt version, then change PCZT_VERSION: {line}");
        }
        let mut known = read(&creator_bytes()).unwrap().names;
        for ironwood in [false, true] {
            let pczt = pczt::parse(&shielded_bytes(ironwood)).unwrap();
            let text = if ironwood { format!("{:#?}", pczt.ironwood()) } else { format!("{:#?}", pczt.orchard()) };
            let fields = debug_fields(&text);
            assert_eq!(fields.len(), 7 + 2 * 28, "{fields:?}");
            for field in &fields {
                assert!(ROLES.iter().any(|roles| &roles.field == field), "{field} has no entry in the role table");
            }
            known.extend(fields);
        }
        for (i, roles) in ROLES.iter().enumerate() {
            assert!(known.iter().any(|field| field == roles.field), "{} is not a field of the pczt crate", roles.field);
            assert!(ROLES[..i].iter().all(|other| other.field != roles.field), "{} has two rows", roles.field);
        }
        assert_eq!(read(&creator_bytes()).unwrap().zip_374_commit, ZIP_374_COMMIT);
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
