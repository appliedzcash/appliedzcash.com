//! Transaction notes: trial decryption of each action of one transaction with one incoming viewing key.
//!
//! `txid::read_actions` gives the actions of the Orchard bundle and of the Ironwood bundle of a v5, v6 or v7
//! transaction. The demo decrypts the full note of each action and its memo of 512 bytes.
//! A transaction is data of a third party. Thus, an action that is invalid is an error. The demo never skips it.
//!
//! A UIVK has the incoming viewing key of the external scope only. Thus, the demo does not show the change
//! notes of a wallet. Those notes are for the internal scope.

use orchard::{
    keys::PreparedIncomingViewingKey,
    note::{ExtractedNoteCommitment, Nullifier, TransmittedNoteCiphertext},
    note_encryption::{IronwoodDomain, NoteBytesData, OrchardDomain},
    primitives::redpallas::{SpendAuth, VerificationKey},
    value::ValueCommitment,
    Action, ActionFromPartsError,
};
use wasm_bindgen::prelude::*;
use zcash_note_encryption::try_note_decryption;

use crate::memo::MemoView;
use crate::txid::{self, read_actions};

/// The payments that one transaction has for one key. The five lists are parallel lists.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Default, PartialEq)]
pub struct TxScan {
    /// The pool of each payment: "Orchard" or "Ironwood".
    pub pools: Vec<String>,
    /// The position of the action in its pool. The first action of a pool has the index 0.
    pub indexes: Vec<u32>,
    /// The amount of each payment in zatoshis, as a decimal string.
    pub amounts: Vec<String>,
    /// The receiving address of each payment.
    pub addresses: Vec<String>,
    /// The memo of each payment.
    pub memos: Vec<MemoView>,
}

/// Decrypts the notes of one transaction (v5, v6 or v7 bytes) that the UIVK can read.
/// The caller must check the txid first.
#[wasm_bindgen]
pub fn decrypt_tx(tx: &[u8], uivk: &str) -> Result<TxScan, JsError> {
    decrypt(tx, uivk).map_err(|error| JsError::new(&error))
}

fn decrypt(tx: &[u8], uivk: &str) -> Result<TxScan, String> {
    let ivk = crate::scan::orchard_ivk(uivk)?;
    scan_tx(tx, &ivk)
}

/// The `orchard::Action` for one action of the transaction. `number` counts from 1, as the page does.
/// A field that is invalid is an error with the pool and the number of the action.
fn parts(pool: &str, number: usize, a: &txid::Action<'_>) -> Result<Action<()>, String> {
    let bad = |what: &str| format!("The {what} of {pool} action {number} is invalid. Thus, the transaction is invalid.");
    let nf = Option::from(Nullifier::from_bytes(a.nullifier)).ok_or_else(|| bad("nullifier"))?;
    let rk = VerificationKey::<SpendAuth>::try_from(*a.rk).map_err(|_| bad("rk"))?;
    let cmx = Option::from(ExtractedNoteCommitment::from_bytes(a.cmx)).ok_or_else(|| bad("cmx"))?;
    let cv = Option::from(ValueCommitment::from_bytes(a.cv)).ok_or_else(|| bad("value commitment"))?;
    let note = TransmittedNoteCiphertext {
        epk_bytes: *a.ephemeral_key,
        enc_ciphertext: NoteBytesData(*a.enc_ciphertext),
        out_ciphertext: *a.out_ciphertext,
    };
    Action::from_parts(nf, rk, cmx, note, cv, ()).map_err(|error| match error {
        ActionFromPartsError::IdentityRk => {
            format!("The rk of {pool} action {number} is the identity point. Thus, the transaction is invalid.")
        }
        ActionFromPartsError::InvalidEpk => bad("ephemeral key"),
        // The enum is non-exhaustive, so a new variant cannot be a compile error. It is still an explicit error.
        _ => format!("The {pool} action {number} is invalid. Thus, the transaction is invalid."),
    })
}

/// Tries each action of the Orchard bundle and of the Ironwood bundle with the key.
fn scan_tx(tx: &[u8], ivk: &PreparedIncomingViewingKey) -> Result<TxScan, String> {
    let actions = read_actions(tx)?;
    let mut out = TxScan::default();
    for (orchard, pool, list) in [(true, "Orchard", &actions.orchard), (false, "Ironwood", &actions.ironwood)] {
        for (index, raw) in list.iter().enumerate() {
            let action = parts(pool, index + 1, raw)?;
            // The domain follows the pool of the action. Orchard 0.16.0 does the same with the note version
            // of the bundle: `Bundle::decrypt_outputs_with_keys` (bundle.rs:675) calls
            // `BundleDomain::for_action(action, self.bundle_version.note_version())`.
            // The two domains differ in the lead byte of the plaintext. Thus, a note of the other pool fails.
            let found = if orchard {
                try_note_decryption(&OrchardDomain::for_action(&action), ivk, &action)
            } else {
                try_note_decryption(&IronwoodDomain::for_action(&action), ivk, &action)
            };
            if let Some((note, address, memo)) = found {
                out.pools.push(pool.into());
                out.indexes.push(index as u32);
                out.amounts.push(note.value().inner().to_string());
                out.addresses.push(crate::testnet_address(&address));
                out.memos.push(crate::memo::received(&memo));
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::txid::{read_actions, tests::{real, real_v7}};
    use orchard::{
        keys::{FullViewingKey, Scope, SpendingKey},
        note::{ExtractedNoteCommitment, Note, NoteVersion, RandomSeed, Rho},
        note_encryption::{IronwoodDomain, IronwoodNoteEncryption, OrchardDomain, OrchardNoteEncryption},
        value::NoteValue,
    };
    use zcash_note_encryption::Domain;

    const ORCHARD: bool = true;
    const IRONWOOD: bool = false;
    /// The offset of each field in an action, and the size of an action.
    const CMX: usize = 96;
    const EPK: usize = 128;
    const ENC: usize = 160;

    fn shop() -> PreparedIncomingViewingKey {
        PreparedIncomingViewingKey::new(&crate::demo_shop_key().to_ivk(Scope::External))
    }

    /// The first real v6 transaction with two Orchard actions and one Ironwood action.
    fn base() -> Vec<u8> {
        real().into_iter().find(|t| t.1 == 6 && t.2 == 2 && t.3 == 1).unwrap().4
    }

    /// The offset of the action in the transaction, and its nullifier.
    fn locate(tx: &[u8], orchard: bool, index: usize) -> (usize, [u8; 32]) {
        let actions = read_actions(tx).unwrap();
        let action = if orchard { &actions.orchard[index] } else { &actions.ironwood[index] };
        (action.cmx.as_ptr() as usize - tx.as_ptr() as usize - CMX, *action.nullifier)
    }

    fn text_memo(text: &str) -> [u8; 512] {
        let mut memo = [0; 512];
        memo[..text.len()].copy_from_slice(text.as_bytes());
        memo
    }

    /// The transaction with a note for address `j` of the demo shop key in one action. The note has its
    /// rho from the nullifier of the action. `version` picks the domain that encrypts the note.
    fn plant(orchard: bool, index: usize, version: NoteVersion, j: u32, value: u64, memo: [u8; 512]) -> Vec<u8> {
        plant_in(base(), orchard, index, version, j, value, memo)
    }

    /// The same as `plant`, in the transaction `tx`.
    fn plant_in(mut tx: Vec<u8>, orchard: bool, index: usize, version: NoteVersion, j: u32, value: u64, memo: [u8; 512]) -> Vec<u8> {
        let (at, nf) = locate(&tx, orchard, index);
        let rho = Rho::from_bytes(&nf).unwrap();
        let recipient = crate::demo_shop_key().address_at(j, Scope::External);
        let rseed = RandomSeed::from_bytes([5; 32], &rho).unwrap();
        let note = Note::from_parts(recipient, NoteValue::from_raw(value), rho, rseed, version).unwrap();
        let cmx = ExtractedNoteCommitment::from(note.commitment()).to_bytes();
        let (epk, enc): ([u8; 32], Vec<u8>) = match version {
            NoteVersion::V2 => {
                let e = OrchardNoteEncryption::new(None, note, memo);
                (OrchardDomain::epk_bytes(e.epk()).0, e.encrypt_note_plaintext().as_ref().to_vec())
            }
            NoteVersion::V3 => {
                let e = IronwoodNoteEncryption::new(None, note, memo);
                (IronwoodDomain::epk_bytes(e.epk()).0, e.encrypt_note_plaintext().as_ref().to_vec())
            }
        };
        tx[at + CMX..at + CMX + 32].copy_from_slice(&cmx);
        tx[at + EPK..at + EPK + 32].copy_from_slice(&epk);
        tx[at + ENC..at + ENC + 580].copy_from_slice(&enc);
        tx
    }

    fn right(orchard: bool) -> NoteVersion {
        if orchard { NoteVersion::V2 } else { NoteVersion::V3 }
    }

    fn pool(orchard: bool) -> &'static str {
        if orchard { "Orchard" } else { "Ironwood" }
    }

    fn address(j: u32) -> String {
        crate::testnet_address(&crate::demo_shop_key().address_at(j, Scope::External))
    }

    /// The transaction with `bytes` written at `field` of one action.
    fn with_field(orchard: bool, index: usize, field: usize, bytes: &[u8]) -> Vec<u8> {
        let mut tx = base();
        let (at, _) = locate(&tx, orchard, index);
        tx[at + field..at + field + bytes.len()].copy_from_slice(bytes);
        tx
    }

    #[test]
    fn finds_a_note_in_each_pool_with_its_amount_memo_and_address() {
        for (orchard, index) in [(ORCHARD, 1), (IRONWOOD, 0)] {
            let tx = plant(orchard, index, right(orchard), 3, 12_345, text_memo("Order 42"));
            let found = scan_tx(&tx, &shop()).unwrap();
            assert_eq!(found.pools, [pool(orchard)]);
            assert_eq!(found.indexes, [index as u32]);
            assert_eq!(found.amounts, ["12345"]);
            assert_eq!(found.addresses, [address(3)]);
            assert_eq!((found.memos[0].kind.as_str(), found.memos[0].text.as_str()), ("text", "Order 42"));
            assert_eq!((found.memos[0].length, found.memos[0].chars), (8, 8));
        }
    }

    #[test]
    fn a_real_transaction_has_no_note_for_the_shop_key() {
        for (id, _, _, _, tx) in real() {
            assert_eq!(scan_tx(&tx, &shop()).unwrap(), TxScan::default(), "{id}");
        }
    }

    #[test]
    fn a_note_of_the_other_pool_in_an_action_is_not_a_payment() {
        for orchard in [ORCHARD, IRONWOOD] {
            // The same fixture with the right domain is found: only the lead byte of the plaintext differs.
            let found = scan_tx(&plant(orchard, 0, right(orchard), 0, 7, [0; 512]), &shop()).unwrap();
            assert_eq!(found.amounts, ["7"], "{}", pool(orchard));
            let wrong = plant(orchard, 0, right(!orchard), 0, 7, [0; 512]);
            assert_eq!(scan_tx(&wrong, &shop()).unwrap(), TxScan::default(), "{}", pool(orchard));
        }
    }

    #[test]
    fn each_kind_of_memo_is_shown() {
        let mut binary = [0; 512];
        binary[..4].copy_from_slice(&[0xFF, 1, 2, 3]);
        let mut no_memo = [0; 512];
        no_memo[0] = 0xF6;
        let lead = |byte: u8| {
            let mut memo = [0; 512];
            memo[..3].copy_from_slice(&[byte, 0x80, 0x41]);
            memo
        };
        let rows = [
            (text_memo("héllo ✓"), "text", "héllo ✓"),
            (no_memo, "no-memo", ""),
            (binary, "arbitrary", ""),
            // 0x80 is not the start of a UTF-8 character.
            (lead(0x80), "invalid-text", ""),
            (lead(0xF5), "arbitrary-f5", ""),
            (lead(0xF7), "reserved", ""),
        ];
        for (memo, kind, text) in rows {
            let found = scan_tx(&plant(IRONWOOD, 0, NoteVersion::V3, 0, 1, memo), &shop()).unwrap();
            let shown = &found.memos[0];
            assert_eq!((shown.kind.as_str(), shown.text.as_str(), shown.first_byte), (kind, text, memo[0]));
            assert_eq!(shown.bytes, hex::encode(memo));
        }
    }

    #[test]
    fn a_different_key_finds_nothing() {
        let sk = SpendingKey::from_bytes([9; 32]).unwrap();
        let other = PreparedIncomingViewingKey::new(&FullViewingKey::from(&sk).to_ivk(Scope::External));
        for orchard in [ORCHARD, IRONWOOD] {
            let tx = plant(orchard, 0, right(orchard), 0, 1, [0; 512]);
            assert_eq!(scan_tx(&tx, &other).unwrap(), TxScan::default());
        }
    }

    #[test]
    fn an_action_that_is_not_valid_is_an_error_that_names_its_pool_and_number() {
        let identity_rk = [0u8; 32];
        use pasta_curves::group::{Group, GroupEncoding};
        // The identity of Pallas has the encoding of 32 zero bytes. The all-ones bytes are not a point.
        assert!(bool::from(pasta_curves::pallas::Point::from_bytes(&[0; 32]).unwrap().is_identity()));
        assert!(bool::from(pasta_curves::pallas::Point::from_bytes(&[0xff; 32]).is_none()));
        for (orchard, index, number) in [(ORCHARD, 1, 2), (IRONWOOD, 0, 1)] {
            let name = pool(orchard);
            let cases = [
                ("nullifier", with_field(orchard, index, 32, &[0xff; 32])),
                ("rk", with_field(orchard, index, 64, &[0xff; 32])),
                ("cmx", with_field(orchard, index, CMX, &[0xff; 32])),
                ("value commitment", with_field(orchard, index, 0, &[0xff; 32])),
                ("ephemeral key", with_field(orchard, index, EPK, &[0xff; 32])),
                ("ephemeral key", with_field(orchard, index, EPK, &[0; 32])),
                ("rk", with_field(orchard, index, 64, &identity_rk)),
            ];
            for (what, tx) in cases {
                let error = scan_tx(&tx, &shop()).err().expect("an error");
                assert!(error.starts_with(&format!("The {what} of {name} action {number} ")), "{error}");
                assert!(error.ends_with(" Thus, the transaction is invalid."), "{error}");
            }
        }
    }

    #[test]
    fn a_cut_transaction_gives_the_read_error() {
        let tx = base();
        for cut in [0, 5, 100, tx.len() - 1] {
            let error = read_actions(&tx[..cut]).err().unwrap();
            assert_eq!(scan_tx(&tx[..cut], &shop()).err(), Some(error), "{cut}");
        }
    }

    #[test]
    fn a_key_that_is_not_a_testnet_uivk_with_an_orchard_key_is_an_error() {
        let tx = base();
        let keys = crate::viewing_keys(&"07".repeat(32)).ok().unwrap();
        assert_eq!(decrypt(&tx, &keys.uivk).unwrap(), TxScan::default());
        assert_eq!(decrypt(&tx, "utest1").err().as_deref(), Some("Paste a UIVK with an Orchard key."));
        assert_eq!(decrypt(&tx, "").err().as_deref(), Some("Paste a UIVK with an Orchard key."));
        use zcash_address::unified::{Encoding, Ivk, Revision, Uitem, Uivk};
        let mainnet = Uivk::try_from_items(
            Revision::R0,
            vec![Uitem::Data(Ivk::Orchard(crate::demo_shop_key().to_ivk(Scope::External).to_bytes()))],
        )
        .unwrap();
        let text = mainnet.encode(&zcash_protocol::consensus::NetworkType::Main);
        assert_eq!(decrypt(&tx, &text).err().as_deref(), Some("Paste a Testnet UIVK."));
    }

    #[test]
    fn a_note_in_each_pool_of_one_transaction_is_found_in_order() {
        let orchard = plant(ORCHARD, 1, NoteVersion::V2, 1, 100, text_memo("first"));
        let both = plant_in(orchard, IRONWOOD, 0, NoteVersion::V3, 2, 200, text_memo("second"));
        let found = scan_tx(&both, &shop()).unwrap();
        assert_eq!(found.pools, ["Orchard", "Ironwood"]);
        assert_eq!(found.indexes, [1, 0]);
        assert_eq!(found.amounts, ["100", "200"]);
        assert_eq!(found.addresses, [address(1), address(2)]);
        assert_eq!((found.memos[0].text.as_str(), found.memos[1].text.as_str()), ("first", "second"));
    }

    #[test]
    fn a_note_in_a_v5_transaction_is_found() {
        let v5 = real().into_iter().find(|t| t.1 == 5).unwrap().4;
        let tx = plant_in(v5, ORCHARD, 1, NoteVersion::V2, 6, 31, text_memo("v5"));
        let found = scan_tx(&tx, &shop()).unwrap();
        assert_eq!((found.pools, found.indexes, found.amounts), (["Orchard"].map(String::from).to_vec(), vec![1], vec!["31".to_string()]));
        assert_eq!(found.memos[0].text, "v5");
    }

    /// A real v7 transaction has Ironwood actions only. The ZIP 248 vector `orchard_to_ironwood` has an
    /// action in each pool.
    fn v7_with_both_pools() -> Vec<u8> {
        let line = include_str!("../testdata/zip_0248_tx.txt").lines().find(|l| l.starts_with("orchard_to_ironwood ")).unwrap();
        hex::decode(line.split(' ').nth(2).unwrap()).unwrap()
    }

    #[test]
    fn a_note_in_a_v7_transaction_is_found_in_its_pool() {
        let mut txs = vec![v7_with_both_pools()];
        txs.extend(real_v7().into_iter().map(|t| t.1));
        for v7 in txs {
            let actions = read_actions(&v7).unwrap();
            for (orchard, count) in [(ORCHARD, actions.orchard.len()), (IRONWOOD, actions.ironwood.len())] {
                if count == 0 {
                    // Only the real transactions can have an empty pool.
                    assert!(orchard && v7 != v7_with_both_pools());
                    continue;
                }
                let tx = plant_in(v7.clone(), orchard, 0, right(orchard), 4, 77, text_memo("v7"));
                let found = scan_tx(&tx, &shop()).unwrap();
                assert_eq!((found.pools, found.indexes, found.amounts), ([pool(orchard)].map(String::from).to_vec(), vec![0], vec!["77".to_string()]));
                assert_eq!(found.memos[0].text, "v7");
            }
        }
    }

    /// The real v7 Testnet transaction of `testdata/tx_v7_shop.txt`: the txid in explorer order and the bytes.
    /// It is at height 4,769,753. It pays 100,000 zatoshis to the demo shop address in the Ironwood pool,
    /// with the memo "Applied Zcash v7 memo test 2026-12-21". The bytes are from `GetTransaction` on
    /// `testnet.zec.rocks`. The bytes of two fetches are the same.
    fn shop_v7() -> (String, Vec<u8>) {
        let line = include_str!("../testdata/tx_v7_shop.txt").trim();
        let (id, hex) = line.split_once(' ').unwrap();
        (id.into(), hex::decode(hex).unwrap())
    }

    const SHOP_ADDRESS: &str = "utest1qzf74qz7g56frxcxlttm475jdqd3wrtzy042kc33myjnhhhzr0mxty70tkzcqfzsfqz0cva4czqy6jz2xvj4y2xjsrwekpg8r5d6xqua";

    #[test]
    fn a_real_v7_transaction_pays_the_shop_key_one_note_with_its_memo() {
        let (id, tx) = shop_v7();
        // The page checks the txid with `tx_id` before it shows a memo. The test does the same.
        assert_eq!(txid::tx_id(&tx).ok().unwrap(), id);
        let found = scan_tx(&tx, &shop()).unwrap();
        assert_eq!(found.pools, ["Ironwood"]);
        assert_eq!(found.amounts, ["100000"]);
        assert_eq!(found.addresses, [SHOP_ADDRESS]);
        assert_eq!((found.memos[0].kind.as_str(), found.memos[0].text.as_str()), ("text", "Applied Zcash v7 memo test 2026-12-21"));
        assert!(!found.memos[0].rejected);
        // The public path of the page gives the same result.
        let uivk = crate::viewing_keys(&"07".repeat(32)).ok().unwrap().uivk;
        assert_eq!(decrypt(&tx, &uivk).unwrap(), found);
    }

    #[test]
    fn a_real_v7_transaction_with_a_changed_note_ciphertext_gives_no_note() {
        let (id, tx) = shop_v7();
        let actions = read_actions(&tx).unwrap();
        let (at, _) = locate(&tx, false, 0);
        assert!(!actions.ironwood.is_empty());
        let mut changed = tx.clone();
        changed[at + ENC + 10] ^= 1;
        // The txid changes too. Thus, the page does not show the memo.
        assert_ne!(txid::tx_id(&changed).ok().unwrap(), id);
        assert_eq!(scan_tx(&changed, &shop()).unwrap(), TxScan::default());
    }

    #[test]
    fn a_note_in_the_orchard_pool_of_a_v7_transaction_is_not_found_in_the_ironwood_pool() {
        let tx = plant_in(v7_with_both_pools(), ORCHARD, 0, NoteVersion::V2, 4, 77, text_memo("v7"));
        assert_eq!(scan_tx(&tx, &shop()).unwrap().pools, ["Orchard"]);
        let wrong = plant_in(v7_with_both_pools(), IRONWOOD, 0, NoteVersion::V2, 4, 77, text_memo("v7"));
        assert_eq!(scan_tx(&wrong, &shop()).unwrap(), TxScan::default());
    }

    #[test]
    fn a_v7_transaction_for_another_key_has_no_note_and_is_no_error() {
        for (id, v7) in real_v7() {
            assert_eq!(scan_tx(&v7, &shop()).unwrap(), TxScan::default(), "{id}");
        }
    }

    #[test]
    fn a_valid_cmx_that_does_not_match_the_note_finds_nothing_and_is_no_error() {
        let tx = plant(ORCHARD, 0, NoteVersion::V2, 0, 9, [0; 512]);
        assert_eq!(scan_tx(&tx, &shop()).unwrap().amounts, ["9"]);
        // The cmx of another action is a valid field element.
        let other = *read_actions(&tx).unwrap().ironwood[0].cmx;
        let (at, _) = locate(&tx, ORCHARD, 0);
        let mut wrong = tx.clone();
        wrong[at + CMX..at + CMX + 32].copy_from_slice(&other);
        assert_eq!(scan_tx(&wrong, &shop()).unwrap(), TxScan::default());
    }
}
