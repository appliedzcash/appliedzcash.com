//! Testnet scan: a reader for compact blocks, and trial decryption of each action with one incoming viewing key.
//!
//! The field numbers are from `walletrpc/compact_formats.proto` at lightwallet-protocol v0.6.0 (299805c).
//! `CompactTx.actions` (field 6) has the Orchard actions. `CompactTx.ironwoodActions` (field 9) has the
//! Ironwood actions. The two fields have the same message type, `CompactOrchardAction`.
//! A block from the server is data of a third party. Thus, a known field with the wrong wire type is an error.
//! A cut field, a field of the wrong size and a bad action are errors too.
//! A field with an unknown number is skipped if its wire type is 0, 1, 2 or 5.

use orchard::{
    keys::{IncomingViewingKey, PreparedIncomingViewingKey},
    note::{ExtractedNoteCommitment, Nullifier},
    note_encryption::{CompactAction, IronwoodDomain, OrchardDomain},
};
use wasm_bindgen::prelude::*;
use zcash_address::unified::{Container, Encoding, Ivk, Uivk};
use zcash_note_encryption::{try_compact_note_decryption, EphemeralKeyBytes};
use zcash_protocol::consensus::NetworkType;

/// The payments that one compact block has for one key. The five lists are parallel lists.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Default, PartialEq)]
pub struct BlockScan {
    pub height: u32,
    pub orchard_actions: u32,
    pub ironwood_actions: u32,
    /// The transaction id of each payment, as hex in the order that wallets and explorers show.
    pub txids: Vec<String>,
    /// The pool of each payment: "Orchard" or "Ironwood".
    pub pools: Vec<String>,
    /// The index of the action of each payment in its pool, in its transaction. The first action has the index 0.
    pub indexes: Vec<u32>,
    /// The amount of each payment in zatoshis, as a decimal string.
    pub amounts: Vec<String>,
    /// The receiving address of each payment.
    pub addresses: Vec<String>,
}

/// One field of a protobuf message. A fixed size field has no value here: no known field has this type.
enum Field<'a> {
    Varint(u64),
    Bytes(&'a [u8]),
    Fixed,
}

const BAD: &str = "The compact block is not valid.";

fn varint(msg: &mut &[u8]) -> Result<u64, String> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
        let (&byte, rest) = msg.split_first().ok_or(BAD)?;
        *msg = rest;
        // The 10th byte has room for bit 63 only. A larger byte is a value of more than 64 bits.
        if shift == 63 && byte > 1 {
            return Err(BAD.into());
        }
        value |= u64::from(byte & 127) << shift;
        if byte & 128 == 0 {
            return Ok(value);
        }
    }
    Err(BAD.into())
}

fn fields(mut msg: &[u8]) -> Result<Vec<(u64, Field<'_>)>, String> {
    let mut out = Vec::new();
    while !msg.is_empty() {
        let tag = varint(&mut msg)?;
        let field = match tag & 7 {
            0 => Field::Varint(varint(&mut msg)?),
            2 => {
                let len = usize::try_from(varint(&mut msg)?).map_err(|_| BAD)?;
                if len > msg.len() {
                    return Err(BAD.into());
                }
                let (bytes, rest) = msg.split_at(len);
                msg = rest;
                Field::Bytes(bytes)
            }
            wire @ (1 | 5) => { msg = msg.get(if wire == 1 { 8 } else { 4 }..).ok_or(BAD)?; Field::Fixed }
            _ => return Err(BAD.into()),
        };
        out.push((tag >> 3, field));
    }
    Ok(out)
}

/// A `CompactOrchardAction`: the nullifier, `cmx`, the ephemeral key and 52 bytes of ciphertext.
/// A missing field or a field of the wrong size is an error. A field with an unknown number is skipped.
fn action(msg: &[u8]) -> Result<CompactAction, String> {
    let (mut nf, mut cmx, mut epk, mut enc) = (None, None, None, None);
    for (number, field) in fields(msg)? {
        match (number, field) {
            (1, Field::Bytes(bytes)) => nf = <[u8; 32]>::try_from(bytes).ok(),
            (2, Field::Bytes(bytes)) => cmx = <[u8; 32]>::try_from(bytes).ok(),
            (3, Field::Bytes(bytes)) => epk = <[u8; 32]>::try_from(bytes).ok(),
            (4, Field::Bytes(bytes)) => enc = <[u8; 52]>::try_from(bytes).ok(),
            (1..=4, _) => return Err(BAD.into()),
            _ => {}
        }
    }
    let nf = nf.and_then(|b| Nullifier::from_bytes(&b).into_option()).ok_or(BAD)?;
    let cmx = cmx.and_then(|b| ExtractedNoteCommitment::from_bytes(&b).into_option()).ok_or(BAD)?;
    Ok(CompactAction::from_parts(nf, cmx, EphemeralKeyBytes(epk.ok_or(BAD)?), enc.ok_or(BAD)?))
}

/// The Orchard incoming viewing key of a Testnet UIVK. The text can have spaces around it.
pub(crate) fn orchard_ivk(uivk: &str) -> Result<PreparedIncomingViewingKey, String> {
    const BAD_KEY: &str = "Paste a UIVK with an Orchard key.";
    let (network, _, uivk) = Uivk::decode(uivk.trim()).map_err(|_| BAD_KEY)?;
    if network != NetworkType::Test {
        return Err("Paste a Testnet UIVK.".into());
    }
    let bytes = uivk
        .items()
        .into_iter()
        .find_map(|item| match item {
            Ivk::Orchard(bytes) => Some(bytes),
            _ => None,
        })
        .ok_or(BAD_KEY)?;
    let ivk = IncomingViewingKey::from_bytes(&bytes).into_option().ok_or(BAD_KEY)?;
    Ok(PreparedIncomingViewingKey::new(&ivk))
}

/// Decodes one compact block and tries each Orchard action and each Ironwood action with the UIVK.
/// A UIVK has the incoming viewing key of the external scope only. Thus, the scan does not find a payment to an
/// internal (change) address of the wallet.
#[wasm_bindgen]
pub fn scan_block(block: &[u8], uivk: &str) -> Result<BlockScan, JsError> {
    let ivk = orchard_ivk(uivk).map_err(|error| JsError::new(&error))?;
    scan(block, Some(&ivk)).map_err(|error| JsError::new(&error))
}

/// Decodes one compact block and counts its actions. It needs no key, so the lists are empty.
#[wasm_bindgen]
pub fn block_actions(block: &[u8]) -> Result<BlockScan, JsError> {
    scan(block, None).map_err(|error| JsError::new(&error))
}

/// The txid of one `CompactTx`, from the fields of the message. If there are two txid fields, the last one is the txid.
/// The textual form of a txid is the hex of the bytes in reverse order. `CompactTx.txid` has protocol order.
fn txid_text(tx: &[(u64, Field<'_>)]) -> Result<String, String> {
    let txid = tx.iter().rev().find_map(|(n, f)| match (n, f) {
        (2, Field::Bytes(bytes)) => Some(*bytes),
        _ => None,
    });
    let mut bytes = <[u8; 32]>::try_from(txid.ok_or(BAD)?).map_err(|_| BAD)?;
    bytes.reverse();
    Ok(hex::encode(bytes))
}

/// A block with no height field has height 0. Proto3 does not write a field that has its default value.
fn scan(block: &[u8], ivk: Option<&PreparedIncomingViewingKey>) -> Result<BlockScan, String> {
    let mut out = BlockScan::default();
    for (number, field) in fields(block)? {
        match (number, field) {
            (2, Field::Varint(height)) => out.height = u32::try_from(height).map_err(|_| BAD)?,
            (7, Field::Bytes(tx)) => {
                let tx = fields(tx)?;
                let txid = txid_text(&tx)?;
                // The index of an action is its position in its pool, in this transaction.
                let (mut orchard_index, mut ironwood_index) = (0u32, 0u32);
                for (n, f) in &tx {
                    let n = *n;
                    let Field::Bytes(bytes) = f else {
                        if matches!(n, 2 | 6 | 9) {
                            return Err(BAD.into());
                        }
                        continue;
                    };
                    if n != 6 && n != 9 {
                        continue;
                    }
                    let compact = action(bytes)?;
                    let orchard = n == 6;
                    let index = if orchard { &mut orchard_index } else { &mut ironwood_index };
                    let position = *index;
                    *index += 1;
                    if orchard {
                        out.orchard_actions += 1;
                    } else {
                        out.ironwood_actions += 1;
                    }
                    let Some(ivk) = ivk else { continue };
                    // The two domains have the same key agreement. Each domain has one lead byte for the plaintext.
                    // Thus, a note of the other pool fails.
                    let found = if orchard {
                        try_compact_note_decryption(&OrchardDomain::for_compact_action(&compact), ivk, &compact)
                    } else {
                        try_compact_note_decryption(&IronwoodDomain::for_compact_action(&compact), ivk, &compact)
                    };
                    if let Some((note, address)) = found {
                        out.txids.push(txid.clone());
                        out.pools.push(if orchard { "Orchard" } else { "Ironwood" }.into());
                        out.indexes.push(position);
                        out.amounts.push(note.value().inner().to_string());
                        out.addresses.push(crate::testnet_address(&address));
                    }
                }
            }
            (2 | 7, _) => return Err(BAD.into()),
            _ => {}
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use orchard::{
        keys::Scope,
        note::{Note, NoteVersion, RandomSeed, Rho},
        note_encryption::{IronwoodNoteEncryption, OrchardNoteEncryption},
        value::NoteValue,
    };
    use zcash_note_encryption::Domain;
    use zcash_protocol::consensus::NetworkType;

    /// A Testnet block with one Ironwood action and no Orchard action, from a public lightwalletd server.
    /// Its one transaction has the txid `REAL_TXID`.
    const REAL_BLOCK: &str = "10aef99d021a20ce1aabeaf854735c8ecd2f92bf5197fb67bfe5574b04481db5a888ee401800002220ab751625918f5a1a5cf70e0d04e79bd990cdd2e2d6e4e058cd3f6014a918000028d1bcbbd8063ac1011220a12d3c88449c9c27e6e8420d269f1bbd2c175447dc3cc0a6dfabf68d072c3ee64a9c010a2028ff9d554bd0ecda68c2389b35887a3963373f292da935c75dfb90336292152812200bb3e7bc0d754784be7b81bdd76258f0cd927ca4b87d025becd97ca0b81706311a2000fc162b0dfee6090638c81602e78b06e5ced1469dacb5a84966b5b595bd4a2f2234b0782f460de5c3f470107edd95a32c15c1733562c8999d09fc2028f2b374b5c56d5969af9356a54f4d5aee1ddb591eb159fa7801420c08aeef18109aaa0f18c9cb5b";
    const REAL_TXID: &str = "e63e2c078df6abdfa6c03cdc4754172cbd1b9f260d42e8e6279c9c44883c2da1";
    const SEED: &str = "0707070707070707070707070707070707070707070707070707070707070707";

    fn varint_bytes(mut value: u64) -> Vec<u8> {
        let mut out = Vec::new();
        while value > 127 {
            out.push(value as u8 | 128);
            value >>= 7;
        }
        out.push(value as u8);
        out
    }

    fn put(out: &mut Vec<u8>, number: u8, bytes: &[u8]) {
        out.push(number << 3 | 2);
        out.extend(varint_bytes(bytes.len() as u64));
        out.extend(bytes);
    }

    fn put_varint(out: &mut Vec<u8>, number: u8, value: u64) {
        out.push(number << 3);
        out.extend(varint_bytes(value));
    }

    /// A compact action with these four fields. Each field can have any size.
    fn raw(nf: &[u8], cmx: &[u8], epk: &[u8], enc: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        for (number, bytes) in [(1, nf), (2, cmx), (3, epk), (4, enc)] {
            put(&mut out, number, bytes);
        }
        out
    }

    /// A compact action with the right sizes. No key opens it.
    fn dummy() -> Vec<u8> {
        raw(&[1; 32], &[2; 32], &[3; 32], &[4; 52])
    }

    /// A compact action that pays `value` to address `j` of the demo shop key. It keeps `size` bytes of ciphertext.
    fn pay(version: NoteVersion, j: u32, value: u64, size: usize) -> Vec<u8> {
        let nf = [3u8; 32];
        let rho = Rho::from_bytes(&nf).unwrap();
        let recipient = crate::demo_shop_key().address_at(j, Scope::External);
        let rseed = RandomSeed::from_bytes([5; 32], &rho).unwrap();
        let note = Note::from_parts(recipient, NoteValue::from_raw(value), rho, rseed, version).unwrap();
        let cmx = ExtractedNoteCommitment::from(note.commitment()).to_bytes();
        let (epk, enc): ([u8; 32], Vec<u8>) = match version {
            NoteVersion::V2 => {
                let e = OrchardNoteEncryption::new(None, note, [0; 512]);
                (OrchardDomain::epk_bytes(e.epk()).0, e.encrypt_note_plaintext().as_ref().to_vec())
            }
            NoteVersion::V3 => {
                let e = IronwoodNoteEncryption::new(None, note, [0; 512]);
                (IronwoodDomain::epk_bytes(e.epk()).0, e.encrypt_note_plaintext().as_ref().to_vec())
            }
        };
        raw(&nf, &cmx, &epk, &enc[..size])
    }

    /// The txid bytes `first` to `first + 31`. They are not a palindrome, so a reversal shows.
    fn txid(first: u8) -> [u8; 32] {
        core::array::from_fn(|i| first + i as u8)
    }

    /// The text of a txid that has the bytes `first` to `first + 31`: the same bytes in reverse order.
    fn txid_hex(first: u8) -> String {
        (first..first + 32).rev().map(|byte| format!("{byte:02x}")).collect()
    }

    fn tx(id: &[u8], actions: &[(u8, Vec<u8>)]) -> Vec<u8> {
        let mut out = Vec::new();
        put(&mut out, 2, id);
        for (number, action) in actions {
            put(&mut out, *number, action);
        }
        out
    }

    fn block(height: u64, txs: &[Vec<u8>]) -> Vec<u8> {
        let mut out = Vec::new();
        put_varint(&mut out, 2, height);
        for tx in txs {
            put(&mut out, 7, tx);
        }
        out
    }

    /// A block with one transaction.
    fn one(height: u64, actions: &[(u8, Vec<u8>)]) -> Vec<u8> {
        block(height, &[tx(&txid(0), actions)])
    }

    fn shop() -> PreparedIncomingViewingKey {
        PreparedIncomingViewingKey::new(&crate::demo_shop_key().to_ivk(Scope::External))
    }

    fn address(j: u32) -> String {
        crate::testnet_address(&crate::demo_shop_key().address_at(j, Scope::External))
    }

    fn counts(found: &BlockScan) -> (u32, u32, u32) {
        (found.height, found.orchard_actions, found.ironwood_actions)
    }

    #[test]
    fn a_real_testnet_block_has_its_height_and_action_counts() {
        let found = scan(&hex::decode(REAL_BLOCK).unwrap(), None).unwrap();
        assert_eq!(counts(&found), (4_684_974, 0, 1));
    }

    #[test]
    fn the_txid_of_a_real_testnet_block_has_the_order_that_explorers_show() {
        let block = hex::decode(REAL_BLOCK).unwrap();
        let txs: Vec<_> = fields(&block)
            .unwrap()
            .into_iter()
            .filter_map(|(n, f)| match (n, f) {
                (7, Field::Bytes(tx)) => Some(tx),
                _ => None,
            })
            .collect();
        assert_eq!(txs.len(), 1);
        assert_eq!(txid_text(&fields(txs[0]).unwrap()).unwrap(), REAL_TXID);
    }

    #[test]
    fn every_transaction_and_every_action_is_counted() {
        let first = tx(&txid(0), &[(6, dummy()), (9, dummy()), (9, dummy())]);
        let second = tx(&txid(32), &[(6, dummy())]);
        assert_eq!(counts(&scan(&block(5, &[first, second]), None).unwrap()), (5, 2, 2));
    }

    #[test]
    fn the_last_value_of_a_repeated_height_is_used() {
        // The rule of protobuf: a field with one value has the last value in the bytes.
        let mut bytes = block(5, &[]);
        put_varint(&mut bytes, 2, 6);
        assert_eq!(scan(&bytes, None).unwrap().height, 6);
    }

    #[test]
    fn a_block_with_no_height_has_height_0() {
        assert_eq!(scan(&[], None).unwrap(), BlockScan::default());
        let no_height = &block(0, &[tx(&txid(0), &[(9, dummy())])])[2..];
        assert_eq!(counts(&scan(no_height, None).unwrap()), (0, 0, 1));
    }

    #[test]
    fn a_field_with_an_unknown_number_is_skipped_at_each_level() {
        let later = |out: &mut Vec<u8>| {
            put_varint(out, 15, 9);
            put(out, 14, b"later");
            out.extend([[13 << 3 | 5; 5].to_vec(), vec![12 << 3 | 1; 9]].concat());
        };
        let mut action = dummy();
        later(&mut action);
        let mut tx = tx(&txid(0), &[(9, action)]);
        later(&mut tx);
        let mut bytes = block(8, &[tx]);
        later(&mut bytes);
        assert_eq!(counts(&scan(&bytes, None).unwrap()), (8, 0, 1));
    }

    #[test]
    fn a_varint_of_ten_bytes_is_read() {
        // The tag is 1 << 63: field number 2^60, wire type 0, with the value 0. It is an unknown field.
        assert!(scan(&[vec![0x80; 9], vec![1, 0]].concat(), None).is_ok());
    }

    #[test]
    fn bad_bytes_are_errors() {
        let good = one(1, &[(9, dummy())]);
        assert!(scan(&good, None).is_ok());
        let vf = |number: u8, value: u64| {
            let mut field = Vec::new();
            put_varint(&mut field, number, value);
            field
        };
        let bf = |number: u8, bytes: &[u8]| {
            let mut field = Vec::new();
            put(&mut field, number, bytes);
            field
        };
        let tx_with = |extra: Vec<u8>| block(1, &[[tx(&txid(0), &[(9, dummy())]), extra].concat()]);
        // A good action comes first, then the bad action.
        let act = |action: Vec<u8>| one(1, &[(9, dummy()), (9, action)]);
        let with = |extra: Vec<u8>| act([dummy(), extra].concat());
        let (mut cut, mut height) = (dummy(), vec![2 << 3]);
        cut.pop(); // The length of the last field is more than the bytes that are left.
        height.extend(varint_bytes(1 << 32));
        let mut cases: Vec<(String, Vec<u8>)> =
            (3..good.len()).map(|n| (format!("block cut at {n}"), good[..n].to_vec())).collect();
        cases.extend(
            [
                ("cut fixed32 field", vec![15 << 3 | 5, 0, 0, 0]),
                ("cut fixed64 field", vec![15 << 3 | 1, 0, 0, 0, 0, 0, 0, 0]),
                ("action with a fixed64 nullifier", with(vec![1 << 3 | 1, 0, 0, 0, 0, 0, 0, 0, 0])),
                ("varint of 11 bytes", vec![0x80; 11]),
                ("varint over 64 bits, 10th byte 2", [vec![0x80; 9], vec![2, 0]].concat()),
                ("varint over 64 bits, 10th byte 0x7f", [vec![0x80; 9], vec![0x7f, 0]].concat()),
                ("height over 32 bits", height),
                ("height as bytes", [good.clone(), bf(2, &[1])].concat()),
                ("vtx as varint", [good.clone(), vf(7, 1)].concat()),
                ("actions (6) as varint", tx_with(vf(6, 1))),
                ("ironwood actions (9) as varint", tx_with(vf(9, 1))),
                ("tx with a cut last field", tx_with(vec![6 << 3 | 2, 5, 1])),
                ("action with a cut last field", act(cut)),
                ("action with four fields and a cut field", with(vec![15 << 3 | 2, 5, 1])),
                ("no nullifier", act([bf(2, &[2; 32]), bf(3, &[3; 32]), bf(4, &[4; 52])].concat())),
            ]
            .map(|(label, bytes)| (label.to_string(), bytes)),
        );
        cases.extend((1..=4).map(|n| (format!("field {n} as varint"), with(vf(n, 1)))));
        let sized = |i: usize, len: usize| {
            let part = |k: usize| vec![k as u8 + 1; if k == i { len } else { [32, 32, 32, 52][k] }];
            act(raw(&part(0), &part(1), &part(2), &part(3)))
        };
        cases.extend([(0, 0), (1, 0), (2, 0), (3, 51), (3, 53)].map(|(i, len)| (format!("field {} of {len} bytes", i + 1), sized(i, len))));
        for (label, bytes) in cases {
            assert_eq!(scan(&bytes, None), Err(BAD.to_string()), "{label}");
        }
    }

    #[test]
    fn bad_scans_are_errors() {
        let one_action = [(9, dummy())];
        let mut txid_as_varint = tx(&txid(0), &one_action);
        put_varint(&mut txid_as_varint, 2, 1);
        let mut no_txid = Vec::new();
        put(&mut no_txid, 9, &dummy());
        let cases = [
            ("no txid", block(1, &[no_txid])),
            ("empty txid", block(1, &[tx(&[], &one_action)])),
            ("txid of 31 bytes", block(1, &[tx(&[7; 31], &one_action)])),
            ("txid of 33 bytes", block(1, &[tx(&[7; 33], &one_action)])),
            ("txid as varint after a txid", block(1, &[txid_as_varint])),
            ("transaction with no txid and no actions", block(1, &[vec![]])),
            ("nullifier that is not a field element", one(1, &[(9, raw(&[0xff; 32], &[2; 32], &[3; 32], &[4; 52]))])),
            ("cmx that is not a field element", one(1, &[(9, raw(&[3; 32], &[0xff; 32], &[3; 32], &[4; 52]))])),
        ];
        assert!(scan(&one(1, &one_action), Some(&shop())).is_ok());
        for (label, bytes) in cases {
            for key in [None, Some(shop())] {
                assert_eq!(scan(&bytes, key.as_ref()), Err(BAD.to_string()), "{label}");
            }
        }
    }

    #[test]
    fn finds_a_payment_in_each_pool() {
        let bytes = one(77, &[(6, pay(NoteVersion::V2, 4, 1000, 52)), (9, pay(NoteVersion::V3, 5, 2500, 52))]);
        let found = scan(&bytes, Some(&shop())).unwrap();
        assert_eq!(counts(&found), (77, 1, 1));
        assert_eq!(found.pools, ["Orchard", "Ironwood"]);
        assert_eq!(found.amounts, ["1000", "2500"]);
        assert_eq!(found.indexes, [0, 0]);
        assert_eq!(found.txids, [txid_hex(0), txid_hex(0)]);
        assert_eq!(found.addresses, [address(4), address(5)]);
        let none = scan(&bytes, None).unwrap(); // block_actions: the counts, and no payment
        assert_eq!((none.orchard_actions, none.ironwood_actions, none.amounts.len()), (1, 1, 0));
        assert!(none.indexes.is_empty());
    }

    #[test]
    fn the_last_txid_of_a_transaction_is_used() {
        let mut one_tx = tx(&txid(0), &[(9, pay(NoteVersion::V3, 1, 10, 52))]);
        put(&mut one_tx, 2, &txid(32));
        let found = scan(&block(9, &[one_tx]), Some(&shop())).unwrap();
        assert_eq!(found.txids, [txid_hex(32)]);
    }

    #[test]
    fn each_payment_has_the_txid_of_its_own_transaction() {
        let first = tx(&txid(0), &[(9, pay(NoteVersion::V3, 1, 10, 52)), (9, pay(NoteVersion::V3, 2, 20, 52))]);
        let second = tx(&txid(32), &[(6, pay(NoteVersion::V2, 3, 30, 52))]);
        let found = scan(&block(9, &[first, second]), Some(&shop())).unwrap();
        assert_eq!(found.pools, ["Ironwood", "Ironwood", "Orchard"]);
        assert_eq!(found.amounts, ["10", "20", "30"]);
        assert_eq!(found.txids, [txid_hex(0), txid_hex(0), txid_hex(32)]);
        assert_eq!(found.addresses, [address(1), address(2), address(3)]);
    }

    #[test]
    fn a_note_in_the_field_of_the_other_pool_is_not_a_payment() {
        let bytes = one(1, &[(9, pay(NoteVersion::V2, 0, 1, 52)), (6, pay(NoteVersion::V3, 0, 1, 52))]);
        let found = scan(&bytes, Some(&shop())).unwrap();
        assert_eq!((found.orchard_actions, found.ironwood_actions), (1, 1));
        assert!(found.amounts.is_empty());
    }

    #[test]
    fn a_different_key_finds_nothing() {
        let sk = orchard::keys::SpendingKey::from_bytes([9; 32]).unwrap();
        let other = PreparedIncomingViewingKey::new(&orchard::keys::FullViewingKey::from(&sk).to_ivk(Scope::External));
        let bytes = one(1, &[(9, pay(NoteVersion::V3, 0, 1, 52))]);
        let found = scan(&bytes, Some(&other)).unwrap();
        assert!(found.amounts.is_empty() && found.indexes.is_empty());
    }

    #[test]
    fn the_uivk_of_the_page_is_the_shop_key() {
        let keys = crate::viewing_keys(SEED).ok().unwrap();
        let bytes = one(1, &[(9, pay(NoteVersion::V3, 0, 42, 52))]);
        assert_eq!(scan(&bytes, Some(&orchard_ivk(&keys.uivk).unwrap())).unwrap().amounts, ["42"]);
        // The text of a pasted key often has spaces around it.
        assert!(orchard_ivk(&format!(" {}\n", keys.uivk)).is_ok());
        assert_eq!(orchard_ivk("utest1").err().as_deref(), Some("Paste a UIVK with an Orchard key."));
    }

    #[test]
    fn a_uivk_of_another_network_or_without_an_orchard_key_is_an_error() {
        use zcash_address::unified::{Revision, Uitem};
        let orchard = crate::demo_shop_key().to_ivk(Scope::External).to_bytes();
        let uivk = |item, network| {
            Uivk::try_from_items(Revision::R0, vec![Uitem::Data(item)]).unwrap().encode(&network)
        };
        assert!(orchard_ivk(&uivk(Ivk::Orchard(orchard), NetworkType::Test)).is_ok());
        let error = |text: String| orchard_ivk(&text).err();
        let testnet = Some("Paste a Testnet UIVK.".to_string());
        let orchard_key = Some("Paste a UIVK with an Orchard key.".to_string());
        assert_eq!(error(uivk(Ivk::Orchard(orchard), NetworkType::Main)), testnet);
        assert_eq!(error(uivk(Ivk::Orchard(orchard), NetworkType::Regtest)), testnet);
        let unknown = Ivk::Unknown { typecode: 0x20, data: vec![1; 32] };
        assert_eq!(error(uivk(unknown, NetworkType::Test)), orchard_key);
    }

    /// Real Testnet compact blocks, from `testdata/blocks.txt`: the txid in explorer order, the height and the
    /// block in hex. Each block has the transaction of the same line in `testdata/txs.txt`.
    /// A lightwalletd server gave them (`zcash-testnet.chainsafe.dev`, 2026-12-10, `GetTransaction` and `GetBlockRange`).
    fn real_blocks() -> Vec<(String, u32, Vec<u8>)> {
        include_str!("../testdata/blocks.txt")
            .lines()
            .map(|line| {
                let f: Vec<&str> = line.split(' ').collect();
                (f[0].into(), f[1].parse().unwrap(), hex::decode(f[2]).unwrap())
            })
            .collect()
    }

    /// The nullifier and the cmx of each action of one pool in the compact transaction `id`, in the order of the block.
    fn compact_pool(block: &[u8], id: &str, number: u64) -> Vec<([u8; 32], [u8; 32])> {
        let mut out = Vec::new();
        for (n, field) in fields(block).unwrap() {
            let (7, Field::Bytes(tx)) = (n, field) else { continue };
            let tx = fields(tx).unwrap();
            if txid_text(&tx).unwrap() != id {
                continue;
            }
            for (n, field) in tx {
                if let (true, Field::Bytes(bytes)) = (n == number, field) {
                    let compact = action(bytes).unwrap();
                    out.push((compact.nullifier().to_bytes(), compact.cmx().to_bytes()));
                }
            }
        }
        out
    }

    #[test]
    fn a_real_compact_block_keeps_the_action_order_of_the_full_transaction() {
        let mut longest = 0;
        for ((id, tx), (block_id, height, block)) in crate::txid::tests::real().into_iter().map(|t| (t.0, t.4)).zip(real_blocks()) {
            assert_eq!(id, block_id);
            assert_eq!(scan(&block, None).unwrap().height, height);
            let full = crate::txid::read_actions(&tx).unwrap();
            for (number, list) in [(6, &full.orchard), (9, &full.ironwood)] {
                let full: Vec<_> = list.iter().map(|a| (*a.nullifier, *a.cmx)).collect();
                assert_eq!(compact_pool(&block, &id, number), full, "{id} field {number}");
                longest = longest.max(full.len());
            }
        }
        // A list of one action has no order. The fixtures have a pool with more actions.
        assert!(longest >= 2);
    }

    #[test]
    fn a_payment_has_the_index_of_its_action_in_its_pool() {
        let first = tx(
            &txid(0),
            &[(6, dummy()), (6, pay(NoteVersion::V2, 1, 10, 52)), (9, dummy()), (9, dummy()), (9, pay(NoteVersion::V3, 2, 20, 52))],
        );
        let second = tx(&txid(32), &[(9, pay(NoteVersion::V3, 3, 30, 52)), (6, pay(NoteVersion::V2, 4, 40, 52))]);
        let found = scan(&block(9, &[first, second]), Some(&shop())).unwrap();
        assert_eq!(found.pools, ["Orchard", "Ironwood", "Ironwood", "Orchard"]);
        assert_eq!(found.amounts, ["10", "20", "30", "40"]);
        // The index counts the actions of one pool in one transaction. It starts again in the next transaction.
        assert_eq!(found.indexes, [1, 2, 0, 0]);
    }
}
