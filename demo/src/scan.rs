//! Testnet scan: a reader for compact blocks. It counts the Orchard actions and the Ironwood actions.
//!
//! The field numbers are from `walletrpc/compact_formats.proto` at lightwallet-protocol v0.6.0 (299805c).
//! `CompactTx.actions` (field 6) has the Orchard actions. `CompactTx.ironwoodActions` (field 9) has the
//! Ironwood actions. The two fields have the same message type, `CompactOrchardAction`.
//! A block from the server is data of a third party. Thus, a known field with the wrong wire type is an error.
//! A cut field, a field of the wrong size and a bad action are errors too.
//! A field with an unknown number is skipped if its wire type is 0 or 2. Wire types 1 and 5 are errors.

use wasm_bindgen::prelude::*;

/// The height of one compact block and the number of its Orchard actions and Ironwood actions.
#[wasm_bindgen]
#[derive(Debug, Default, PartialEq)]
pub struct BlockScan {
    pub height: u32,
    pub orchard_actions: u32,
    pub ironwood_actions: u32,
}

/// One field of a protobuf message: a varint or a byte string.
enum Field<'a> {
    Varint(u64),
    Bytes(&'a [u8]),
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

/// Each field of a message. Compact blocks have varint fields and byte fields only.
/// Thus, a field of wire type 1 or 5 is an error. The reader skips a field with an unknown number.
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
            _ => return Err(BAD.into()),
        };
        out.push((tag >> 3, field));
    }
    Ok(out)
}

/// A `CompactOrchardAction`: the nullifier, `cmx`, the ephemeral key and 52 bytes of ciphertext.
/// A missing field or a field of the wrong size is an error. A field with an unknown number is skipped.
fn action(msg: &[u8]) -> Result<([u8; 32], [u8; 32], [u8; 32], [u8; 52]), String> {
    let (mut nf, mut cmx, mut epk, mut enc) = (None, None, None, None);
    for (number, field) in fields(msg)? {
        match (number, field) {
            (1, Field::Bytes(bytes)) => nf = <[u8; 32]>::try_from(bytes).ok(),
            (2, Field::Bytes(bytes)) => cmx = <[u8; 32]>::try_from(bytes).ok(),
            (3, Field::Bytes(bytes)) => epk = <[u8; 32]>::try_from(bytes).ok(),
            (4, Field::Bytes(bytes)) => enc = <[u8; 52]>::try_from(bytes).ok(),
            (1..=4, Field::Varint(_)) => return Err(BAD.into()),
            _ => {}
        }
    }
    Ok((nf.ok_or(BAD)?, cmx.ok_or(BAD)?, epk.ok_or(BAD)?, enc.ok_or(BAD)?))
}

/// Decodes one compact block and counts its Orchard actions and its Ironwood actions.
#[wasm_bindgen]
pub fn block_actions(block: &[u8]) -> Result<BlockScan, JsError> {
    scan(block).map_err(|error| JsError::new(&error))
}

/// A block with no height field has height 0. Proto3 does not write a field that has its default value.
fn scan(block: &[u8]) -> Result<BlockScan, String> {
    let mut out = BlockScan::default();
    for (number, field) in fields(block)? {
        match (number, field) {
            (2, Field::Varint(height)) => out.height = u32::try_from(height).map_err(|_| BAD)?,
            (7, Field::Bytes(tx)) => {
                for (n, f) in fields(tx)? {
                    match (n, f) {
                        (6 | 9, Field::Bytes(bytes)) => {
                            action(bytes)?;
                            if n == 6 {
                                out.orchard_actions += 1;
                            } else {
                                out.ironwood_actions += 1;
                            }
                        }
                        (6 | 9, Field::Varint(_)) => return Err(BAD.into()),
                        _ => {}
                    }
                }
            }
            (2, Field::Bytes(_)) | (7, Field::Varint(_)) => return Err(BAD.into()),
            _ => {}
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Testnet block with one Ironwood action and no Orchard action, from a public lightwalletd server.
    const REAL_BLOCK: &str = "10aef99d021a20ce1aabeaf854735c8ecd2f92bf5197fb67bfe5574b04481db5a888ee401800002220ab751625918f5a1a5cf70e0d04e79bd990cdd2e2d6e4e058cd3f6014a918000028d1bcbbd8063ac1011220a12d3c88449c9c27e6e8420d269f1bbd2c175447dc3cc0a6dfabf68d072c3ee64a9c010a2028ff9d554bd0ecda68c2389b35887a3963373f292da935c75dfb90336292152812200bb3e7bc0d754784be7b81bdd76258f0cd927ca4b87d025becd97ca0b81706311a2000fc162b0dfee6090638c81602e78b06e5ced1469dacb5a84966b5b595bd4a2f2234b0782f460de5c3f470107edd95a32c15c1733562c8999d09fc2028f2b374b5c56d5969af9356a54f4d5aee1ddb591eb159fa7801420c08aeef18109aaa0f18c9cb5b";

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

    /// The txid bytes `first` to `first + 31`. They are not a palindrome, so a reversal shows.
    fn txid(first: u8) -> [u8; 32] {
        core::array::from_fn(|i| first + i as u8)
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

    fn counts(found: &BlockScan) -> (u32, u32, u32) {
        (found.height, found.orchard_actions, found.ironwood_actions)
    }

    #[test]
    fn a_real_testnet_block_has_its_height_and_action_counts() {
        let found = scan(&hex::decode(REAL_BLOCK).unwrap()).unwrap();
        assert_eq!(counts(&found), (4_684_974, 0, 1));
    }

    #[test]
    fn every_transaction_and_every_action_is_counted() {
        let first = tx(&txid(0), &[(6, dummy()), (9, dummy()), (9, dummy())]);
        let second = tx(&txid(32), &[(6, dummy())]);
        assert_eq!(counts(&scan(&block(5, &[first, second])).unwrap()), (5, 2, 2));
    }

    #[test]
    fn the_last_value_of_a_repeated_height_is_used() {
        // The rule of protobuf: a field with one value has the last value in the bytes.
        let mut bytes = block(5, &[]);
        put_varint(&mut bytes, 2, 6);
        assert_eq!(scan(&bytes).unwrap().height, 6);
    }

    #[test]
    fn a_block_with_no_height_has_height_0() {
        assert_eq!(scan(&[]).unwrap(), BlockScan::default());
        assert_eq!(counts(&scan(&block(0, &[tx(&txid(0), &[(9, dummy())])])[2..]).unwrap()), (0, 0, 1)); // no height
    }

    #[test]
    fn a_field_with_an_unknown_number_is_skipped_at_each_level() {
        let mut action = dummy();
        put_varint(&mut action, 15, 9);
        put(&mut action, 14, b"later");
        let mut tx = tx(&txid(0), &[(9, action)]);
        put_varint(&mut tx, 15, 9);
        put(&mut tx, 14, b"later");
        let mut bytes = block(8, &[tx]);
        put_varint(&mut bytes, 15, 9);
        put(&mut bytes, 14, b"later");
        assert_eq!(counts(&scan(&bytes).unwrap()), (8, 0, 1));
    }

    #[test]
    fn a_varint_of_ten_bytes_is_read() {
        // The tag is 1 << 63: field number 2^60, wire type 0, with the value 0. It is an unknown field.
        assert!(scan(&[vec![0x80; 9], vec![1, 0]].concat()).is_ok());
    }

    #[test]
    fn bad_bytes_are_errors() {
        let good = one(1, &[(9, dummy())]);
        assert!(scan(&good).is_ok());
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
                ("fixed32 field", vec![0x0d, 0, 0, 0, 0]),
                ("fixed64 field", vec![0x09, 0, 0, 0, 0, 0, 0, 0, 0]),
                ("varint of 11 bytes", vec![0x80; 11]),
                ("varint over 64 bits, 10th byte 2", [vec![0x80; 9], vec![2, 0]].concat()),
                ("varint over 64 bits, 10th byte 0x7f", [vec![0x80; 9], vec![0x7f, 0]].concat()),
                ("height over 32 bits", height),
                ("height as bytes", [good.clone(), bf(2, &[1])].concat()),
                ("vtx as varint", [good.clone(), vf(7, 1)].concat()),
                ("actions (6) as varint", tx_with(vf(6, 1))),
                ("ironwood actions (9) as varint", tx_with(vf(9, 1))),
                ("tx with a cut last field", tx_with(vec![6 << 3 | 2, 5, 1])),
                ("nullifier as varint", with(vf(1, 1))),
                ("cmx as varint", with(vf(2, 1))),
                ("ephemeral key as varint", with(vf(3, 1))),
                ("ciphertext as varint", with(vf(4, 1))),
                ("action with a cut last field", act(cut)),
                ("action with four fields and a cut field", with(vec![15 << 3 | 2, 5, 1])),
                ("no nullifier", act([bf(2, &[2; 32]), bf(3, &[3; 32]), bf(4, &[4; 52])].concat())),
                ("empty nullifier", act(raw(&[], &[2; 32], &[3; 32], &[4; 52]))),
                ("empty cmx", act(raw(&[1; 32], &[], &[3; 32], &[4; 52]))),
                ("empty ephemeral key", act(raw(&[1; 32], &[2; 32], &[], &[4; 52]))),
                ("ciphertext of 51 bytes", act(raw(&[1; 32], &[2; 32], &[3; 32], &[4; 51]))),
                ("ciphertext of 53 bytes", act(raw(&[1; 32], &[2; 32], &[3; 32], &[4; 53]))),
            ]
            .map(|(label, bytes)| (label.to_string(), bytes)),
        );
        for (label, bytes) in cases {
            assert_eq!(scan(&bytes), Err(BAD.to_string()), "{label}");
        }
    }
}
