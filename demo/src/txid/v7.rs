//! The txid of a version 7 transaction (ZIP 248).
//!
//! A v7 transaction has a header and three maps. The keys of each map are bundle types. The first
//! map has the value pool deltas. The second map has the effecting data of each bundle, and the
//! third map has the authorizing data. The txid is a digest of the header, of the deltas and of one
//! digest for the effecting data of each bundle.
//!
//! The demo reads the maps of all v7 transactions, and applies the parsing rules of ZIP 248 to
//! them. The demo decodes the Orchard (type 3) and Ironwood (type 4) bundles at variant 0, and
//! applies the bundle-aware parsing rules to them. For other bundles, the demo gives
//! an error. A delta needs no decoding, thus the demo reads the deltas of all bundle types.

use super::{branch_personal, bundle_digest, hash, hasher, Bundle, Reader, ORCHARD_ACTION, SIGNATURE};
use std::collections::BTreeMap;

/// The first 8 bytes of a v7 transaction: the header 0x80000007 and the version group ID
/// 0x8787A320, little-endian.
pub(super) const HEADER: [u8; 8] = [0x07, 0x00, 0x00, 0x80, 0x20, 0xa3, 0x87, 0x87];

const ORCHARD: u64 = 3;
const IRONWOOD: u64 = 4;
const ORCHARD_V7: [&[u8; 16]; 4] = [b"ZTxIdOrchardH_v7", b"ZTxIdOrcActCHash", b"ZTxIdOrcActMHash", b"ZTxIdOrcActNHash"];
const IRONWOOD_V7: [&[u8; 16]; 4] =
    [b"ZTxIdIronwd_Hash", b"ZTxIdIrnActCH_v6", b"ZTxIdIrnActMH_v6", b"ZTxIdIrnActNH_v6"];

const OTHER_BUNDLE: &str = "The demo reads only Orchard and Ironwood bundles of variant 0 in a version 7 transaction.";
const ORDER: &str = "A map in the transaction has its bundle types in the wrong order.";
const ZERO_DELTA: &str = "A value pool delta in the transaction is zero.";
const VARIANT: &str = "Two entries for one bundle type in the transaction have different variants.";
const NO_EFFECT: &str = "The transaction has authorizing data for a bundle without effecting data.";
const AFTER_LAST: &str = "The transaction has bytes after its last field.";
const BUNDLE_AFTER_LAST: &str = "A bundle in the transaction has bytes after its last field.";
const NO_ACTIONS: &str = "An Orchard or Ironwood bundle has no action.";
const FLAGS: &str = "The flags of an Orchard or Ironwood bundle have a reserved bit with the value 1.";
const PROOF_SIZE: &str =
    "The size of the proofs of an Orchard or Ironwood bundle is incorrect for its number of actions.";
const NO_SIGHASH: &str = "A signature in the transaction has no sighash information.";
const SIGHASH_DATA: &str = "A signature of sighash variant 0 has associated data.";

/// One entry of a map. `key` contains the bundle type and the variant, as in the transaction.
/// `data` contains the bundle data, or the full entry for a value pool delta.
struct Entry<'a> {
    kind: u64,
    variant: u64,
    key: &'a [u8],
    data: &'a [u8],
}

/// Reads one map. `variants` has the variant of each bundle type in the maps that were read before.
fn map<'a>(r: &mut Reader<'a>, deltas: bool, variants: &mut BTreeMap<u64, u64>) -> Result<Vec<Entry<'a>>, String> {
    let n = r.count(if deltas { 10 } else { 3 })?;
    let mut entries: Vec<Entry> = Vec::new();
    for _ in 0..n {
        let start = r.at;
        let (kind, variant) = (r.compact_size()?, r.compact_size()?);
        let key = &r.bytes[start..r.at];
        if entries.last().is_some_and(|last| kind <= last.kind) {
            return Err(ORDER.into());
        }
        if *variants.entry(kind).or_insert(variant) != variant {
            return Err(VARIANT.into());
        }
        let data = if deltas {
            if r.take(8)?.iter().all(|&b| b == 0) {
                return Err(ZERO_DELTA.into());
            }
            &r.bytes[start..r.at]
        } else {
            let len = r.count(1)?;
            r.take(len)?
        };
        entries.push(Entry { kind, variant, key, data });
    }
    Ok(entries)
}

/// The txid of the v7 transaction in `bytes`, in the byte order of the digest.
pub(super) fn txid(bytes: &[u8]) -> Result<[u8; 32], String> {
    let mut r = Reader { bytes, at: 0 };
    let header = r.take(16)?;
    let mut variants = BTreeMap::new();
    let deltas = map(&mut r, true, &mut variants)?;
    let effects = map(&mut r, false, &mut variants)?;
    let auths = map(&mut r, false, &mut variants)?;
    if r.left() > 0 {
        return Err(AFTER_LAST.into());
    }
    // The entries of each map are in increasing order of bundle type, thus a binary search finds them.
    if auths.iter().any(|a| effects.binary_search_by_key(&a.kind, |e| e.kind).is_err()) {
        return Err(NO_EFFECT.into());
    }

    // The parsing rules of all bundles apply before the demo refuses a bundle that it cannot read.
    let mut other_bundle = false;
    let mut effects_digest = hasher(b"ZTxIdEffBnd_Hash");
    for e in &effects {
        let auth = auths.binary_search_by_key(&e.kind, |a| a.kind).ok().map(|i| auths[i].data);
        let digest = match (e.kind, e.variant) {
            (ORCHARD, 0) => actions(e.data, auth, &ORCHARD_V7)?,
            (IRONWOOD, 0) => actions(e.data, auth, &IRONWOOD_V7)?,
            _ => {
                other_bundle = true;
                continue;
            }
        };
        effects_digest.update(e.key);
        effects_digest.update(&digest);
    }
    if other_bundle {
        return Err(OTHER_BUNDLE.into());
    }
    let deltas: Vec<&[u8]> = deltas.iter().map(|d| d.data).collect();
    Ok(hash(
        &branch_personal(b"ZcashTxHash_", &header[8..12]),
        &[
            &hash(b"ZTxIdHeadersH_v7", &[header]),
            &hash(b"ZTxIdVPDeltaHash", &deltas),
            effects_digest.finalize().as_bytes(),
        ],
    ))
}

fn end(r: &Reader) -> Result<(), String> {
    if r.left() > 0 {
        return Err(BUNDLE_AFTER_LAST.into());
    }
    Ok(())
}

/// Reads one signature: the sighash information, then 64 bytes. Sighash variant 0 is the only
/// variant of the Orchard and Ironwood bundles, and it has no associated data.
fn signature(r: &mut Reader) -> Result<(), String> {
    let len = r.count(1)?;
    match r.take(len)? {
        [] => return Err(NO_SIGHASH.into()),
        [0, _, ..] => return Err(SIGHASH_DATA.into()),
        _ => {}
    }
    r.take(SIGNATURE)?;
    Ok(())
}

/// The digest of the effecting data of an Orchard or Ironwood bundle. The demo also reads the
/// authorizing data: the anchor, the proofs, one signature for each action and the binding
/// signature.
fn actions(effects: &[u8], auth: Option<&[u8]>, personal: &[&[u8; 16]; 4]) -> Result<[u8; 32], String> {
    let mut r = Reader { bytes: effects, at: 0 };
    let n = r.count(ORCHARD_ACTION)?;
    if n == 0 {
        return Err(NO_ACTIONS.into());
    }
    let mut b = Bundle::default();
    for _ in 0..n {
        b.actions.push(r.take(ORCHARD_ACTION)?);
    }
    b.flags = r.take(1)?;
    end(&r)?;
    if b.flags[0] & !0b111 != 0 {
        return Err(FLAGS.into());
    }
    if let Some(auth) = auth {
        let mut r = Reader { bytes: auth, at: 0 };
        r.take(32)?;
        let size = 2720 + 2272 * n;
        if r.compact_size()? != size as u64 {
            return Err(PROOF_SIZE.into());
        }
        r.take(size)?;
        for _ in 0..=n {
            signature(&mut r)?;
        }
        end(&r)?;
    }
    // The v7 digest has no value balance and no anchor. Thus, the fields of the bundle are empty.
    Ok(bundle_digest(&b, personal, true))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::txid::ENDS_EARLY;

    /// Lines of the ZIP 248 test vectors of zcash-test-vectors, from `test-vectors/json/` at
    /// commit 935b1c5 (https://github.com/zcash/zcash-test-vectors). License: MIT OR Apache-2.0.
    /// In `zip_0248_tx.txt`, each line has the scenario name, the txid in the byte order of the
    /// digest, and the transaction in hex. In `zip_0248_invalid.txt`, each line has the name and
    /// the transaction in hex. The fields have a space between them.
    fn lines(text: &'static str) -> Vec<Vec<&'static str>> {
        text.lines().map(|line| line.split(' ').collect()).collect()
    }

    fn error(tx: &str) -> String {
        super::super::text_txid(&hex::decode(tx).unwrap()).unwrap_err()
    }

    #[test]
    fn test_vectors() {
        let vectors = lines(include_str!("../../testdata/zip_0248_tx.txt"));
        assert_eq!(vectors.len(), 4);
        for v in &vectors[..3] {
            assert_eq!(hex::encode(txid(&hex::decode(v[2]).unwrap()).unwrap()), v[1], "{}", v[0]);
        }
        // A transparent bundle and a coinbase bundle.
        assert_eq!(error(vectors[3][2]), OTHER_BUNDLE);
    }

    /// Two Ironwood transactions of Testnet blocks 4,735,599 and 4,735,334, from
    /// `testnet.zec.rocks` (2026-12-14, `GetTransaction`). Each line has the txid in explorer
    /// order and the transaction in hex.
    #[test]
    fn real_v7_transactions() {
        for v in lines(include_str!("../../testdata/txs_v7.txt")) {
            assert_eq!(super::super::text_txid(&hex::decode(v[1]).unwrap()).unwrap(), v[0]);
            assert_eq!(error(&format!("{}00", v[1])), AFTER_LAST);
        }
    }

    #[test]
    fn invalid_test_vectors_are_errors() {
        let vectors = lines(include_str!("../../testdata/zip_0248_invalid.txt"));
        assert_eq!(vectors.len(), 18);
        for v in &vectors {
            let expected = match v[0] {
                "header_foverwintered_unset" | "header_wrong_version_group_id" => {
                    "The demo reads version 5 and version 6 transactions only."
                }
                "truncated_transaction" | "bundle_length_exceeds_data" => ENDS_EARLY,
                "noncanonical_compactsize" => "A count in the transaction is not in its shortest encoding.",
                "variant_mismatch_delta_vs_effect" => VARIANT,
                "value_pool_delta_zero" => ZERO_DELTA,
                "auth_without_effect" | "orchard_effects_with_ironwood_auth" => NO_EFFECT,
                "orchard_reserved_flag_bit" => FLAGS,
                "orchard_wrong_proof_size" => PROOF_SIZE,
                "orchard_empty_bundle" | "orchard_flags_without_actions" => NO_ACTIONS,
                _ => ORDER,
            };
            assert_eq!(error(v[1]), expected, "{}", v[0]);
        }
    }

    #[test]
    fn bundle_rules() {
        let sig = |bytes: &[u8]| signature(&mut Reader { bytes, at: 0 });
        assert_eq!(sig(&[[0].as_slice(), &[0; 64]].concat()), Err(NO_SIGHASH.into()));
        assert_eq!(sig(&[[2, 0, 1].as_slice(), &[0; 64]].concat()), Err(SIGHASH_DATA.into()));
        assert_eq!(sig(&[[1, 0].as_slice(), &[0; 64]].concat()), Ok(()));
        let one_action = [[1].as_slice(), &[0; ORCHARD_ACTION]].concat();
        assert!(actions(&[one_action.as_slice(), &[7]].concat(), None, &ORCHARD_V7).is_ok());
        assert_eq!(actions(&[one_action.as_slice(), &[8]].concat(), None, &ORCHARD_V7), Err(FLAGS.into()));
        // Each bundle uses all its bytes: the effecting data and the authorizing data.
        let effects = [one_action.as_slice(), &[0]].concat();
        let after = [effects.as_slice(), &[0]].concat();
        assert_eq!(actions(&after, None, &ORCHARD_V7), Err(BUNDLE_AFTER_LAST.into()));
        let one_sig = [[1, 0].as_slice(), &[0; 64]].concat();
        // The anchor, the size 2720 + 2272 = 4992 of the proofs, the proofs and two signatures.
        let auth = [[0; 32].as_slice(), &[0xfd, 0x80, 0x13], &[0; 4992], &one_sig, &one_sig].concat();
        assert!(actions(&effects, Some(&auth), &ORCHARD_V7).is_ok());
        let after = [auth.as_slice(), &[0]].concat();
        assert_eq!(actions(&effects, Some(&after), &ORCHARD_V7), Err(BUNDLE_AFTER_LAST.into()));
        let delta_256 = [1, 5, 0, 0, 1, 0, 0, 0, 0, 0, 0];
        assert!(map(&mut Reader { bytes: &delta_256, at: 0 }, true, &mut BTreeMap::new()).is_ok());
        // An Orchard bundle at variant 1, and at variant 0.
        let tx = |variant| [HEADER.as_slice(), &[0; 8], &[0, 1, 3, variant, 0, 0]].concat();
        assert_eq!(txid(&tx(1)), Err(OTHER_BUNDLE.into()));
        assert_eq!(txid(&tx(0)), Err(ENDS_EARLY.into()));
    }
}
