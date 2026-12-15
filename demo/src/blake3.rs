//! BLAKE3 `derive_key` for inputs of at most 64 bytes.
//!
//! ZIP 2005 derives `qk` with BLAKE3. The context string and the key material each fit in one block
//! of one chunk, so the demo needs only the compression function, and no tree. A longer input is
//! refused. The demo has its own code for this hash, so that it needs no new crate. Other demo
//! modules use `blake2b_simd`.
//!
//! The tests check the official `derive_key` vectors of BLAKE3 for the lengths that fit in one block.

const IV: [u32; 8] = [
    0x6A09_E667, 0xBB67_AE85, 0x3C6E_F372, 0xA54F_F53A, 0x510E_527F, 0x9B05_688C, 0x1F83_D9AB, 0x5BE0_CD19,
];
const PERMUTATION: [usize; 16] = [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8];

const CHUNK_START: u32 = 1;
const CHUNK_END: u32 = 2;
const ROOT: u32 = 8;
const DERIVE_KEY_CONTEXT: u32 = 32;
const DERIVE_KEY_MATERIAL: u32 = 64;

fn mix(v: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize, x: u32, y: u32) {
    v[a] = v[a].wrapping_add(v[b]).wrapping_add(x);
    v[d] = (v[d] ^ v[a]).rotate_right(16);
    v[c] = v[c].wrapping_add(v[d]);
    v[b] = (v[b] ^ v[c]).rotate_right(12);
    v[a] = v[a].wrapping_add(v[b]).wrapping_add(y);
    v[d] = (v[d] ^ v[a]).rotate_right(8);
    v[c] = v[c].wrapping_add(v[d]);
    v[b] = (v[b] ^ v[c]).rotate_right(7);
}

/// The first 32 bytes of the root output, when `input` is the only block of the only chunk.
fn one_block(key: [u32; 8], input: &[u8], flags: u32) -> Result<[u8; 32], String> {
    if input.len() > 64 {
        return Err(format!("The input has {} bytes. The demo can calculate BLAKE3 for at most 64 bytes.", input.len()));
    }
    let mut padded = [0u8; 64];
    padded[..input.len()].copy_from_slice(input);
    let mut m: [u32; 16] = std::array::from_fn(|i| u32::from_le_bytes(padded[4 * i..4 * i + 4].try_into().unwrap()));

    let flags = flags | CHUNK_START | CHUNK_END | ROOT;
    let mut v = [0u32; 16];
    v[..8].copy_from_slice(&key);
    v[8..12].copy_from_slice(&IV[..4]);
    v[14] = input.len() as u32;
    v[15] = flags;
    for round in 0..7 {
        for (a, b, c, d, i) in [(0, 4, 8, 12, 0), (1, 5, 9, 13, 2), (2, 6, 10, 14, 4), (3, 7, 11, 15, 6)] {
            mix(&mut v, a, b, c, d, m[i], m[i + 1]);
        }
        for (a, b, c, d, i) in [(0, 5, 10, 15, 8), (1, 6, 11, 12, 10), (2, 7, 8, 13, 12), (3, 4, 9, 14, 14)] {
            mix(&mut v, a, b, c, d, m[i], m[i + 1]);
        }
        if round < 6 {
            m = PERMUTATION.map(|i| m[i]);
        }
    }
    let mut out = [0u8; 32];
    for i in 0..8 {
        out[4 * i..4 * i + 4].copy_from_slice(&(v[i] ^ v[i + 8]).to_le_bytes());
    }
    Ok(out)
}

/// BLAKE3.derive_key(`context`, `material`, 32). The context and the material have at most 64 bytes each.
pub(crate) fn derive_key(context: &str, material: &[u8]) -> Result<[u8; 32], String> {
    let context_key = one_block(IV, context.as_bytes(), DERIVE_KEY_CONTEXT)?;
    let key = std::array::from_fn(|i| u32::from_le_bytes(context_key[4 * i..4 * i + 4].try_into().unwrap()));
    one_block(key, material, DERIVE_KEY_MATERIAL)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONTEXT: &str = "BLAKE3 2019-12-27 16:29:52 test vectors context";

    /// The official vectors: the input is the bytes 0, 1, 2, ... 250, 0, 1, ... of the given length.
    const VECTORS: [(usize, &str); 11] = [
        (0, "2cc39783c223154fea8dfb7c1b1660f2ac2dcbd1c1de8277b0b0dd39b7e50d7d"),
        (1, "b3e2e340a117a499c6cf2398a19ee0d29cca2bb7404c73063382693bf66cb06c"),
        (2, "1f166565a7df0098ee65922d7fea425fb18b9943f19d6161e2d17939356168e6"),
        (3, "440aba35cb006b61fc17c0529255de438efc06a8c9ebf3f2ddac3b5a86705797"),
        (4, "f46085c8190d69022369ce1a18880e9b369c135eb93f3c63550d3e7630e91060"),
        (5, "1f24eda69dbcb752847ec3ebb5dd42836d86e58500c7c98d906ecd82ed9ae47f"),
        (6, "be96b30b37919fe4379dfbe752ae77b4f7e2ab92f7ff27435f76f2f065f6a5f4"),
        (7, "dc3b6485f9d94935329442916b0d059685ba815a1fa2a14107217453a7fc9f0e"),
        (8, "2b166978cef14d9d438046c720519d8b1cad707e199746f1562d0c87fbd32940"),
        (63, "b6451e30b953c206e34644c6803724e9d2725e0893039cfc49584f991f451af3"),
        (64, "a5c4a7053fa86b64746d4bb688d06ad1f02a18fce9afd3e818fefaa7126bf73e"),
    ];

    #[test]
    fn official_vectors() {
        for (len, expected) in VECTORS {
            let input: Vec<u8> = (0..len).map(|i| (i % 251) as u8).collect();
            assert_eq!(hex::encode(derive_key(CONTEXT, &input).unwrap()), expected, "length {len}");
        }
    }

    #[test]
    fn zip_2005_context() {
        let context = "Zcash ZIP 2005 qk-derivation v1";
        let qsk: Vec<u8> = (0..32).collect();
        assert_eq!(
            hex::encode(derive_key(context, &qsk).unwrap()),
            "84e6c0f8e74f5860e7a242b2db58fe2163501191bc392309113ca8d77464bfe8"
        );
    }

    #[test]
    fn refuses_more_than_one_block() {
        assert!(derive_key(CONTEXT, &[0; 64]).is_ok());
        assert!(derive_key(CONTEXT, &[0; 65]).is_err());
        assert!(derive_key(&"c".repeat(64), &[0; 32]).is_ok());
        assert!(derive_key(&"c".repeat(65), &[0; 32]).is_err());
    }
}
