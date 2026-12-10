//! Memos: the 512 bytes of a memo, its padding and its kind (ZIP 302).
//!
//! The `zcash_protocol` crate encodes the memo, pads it with zero bytes and reads it back. The
//! kind comes from the first byte, with the names of ZIP 302. The crate gives the name "future"
//! to `0xF5`. ZIP 302 calls `0xF5` arbitrary data, so the demo uses its own names.
//!
//! The demo rejects a memo of more than 512 bytes. For long text, it also gives the last
//! character boundary at or before byte 512: the place where a wallet that cuts text must cut.

use core::str::FromStr;

use wasm_bindgen::prelude::*;
use zcash_protocol::memo::{Error as MemoError, Memo, MemoBytes};

/// The size of each memo, in bytes.
const MEMO_SIZE: usize = 512;

/// A memo and the facts that the demo shows about it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[wasm_bindgen(getter_with_clone)]
pub struct MemoView {
    /// The 512 bytes in hex. It is empty when the demo rejects the memo.
    pub bytes: String,
    /// The bytes before the padding: the UTF-8 bytes of the text, or the bytes in hex.
    pub length: u32,
    /// The Unicode code points of the text. It is 0 for bytes in hex.
    pub chars: u32,
    /// True when the memo has more than 512 bytes. The demo then makes no memo.
    pub rejected: bool,
    /// For long text: the last character boundary at or before byte 512.
    pub cut_bytes: u32,
    /// For long text: the code points before `cut_bytes`.
    pub cut_chars: u32,
    /// The first byte of the memo.
    pub first_byte: u8,
    /// The ZIP 302 kind: "text", "invalid-text", "no-memo", "arbitrary-f5", "arbitrary" or "reserved".
    pub kind: String,
    /// For a text memo: the text that a reader gets back.
    pub text: String,
    /// The zero bytes at the end of the input. A reader of a text memo strips them.
    pub trailing_zeros: u32,
}

/// Encodes text as a memo, as a wallet does.
#[wasm_bindgen]
pub fn memo_text(text: &str) -> MemoView {
    from_text(text)
}

/// Makes a memo from bytes in hex. Spaces and line breaks between the bytes are permitted.
#[wasm_bindgen]
pub fn memo_hex(hex: &str) -> Result<MemoView, JsError> {
    from_hex(hex).map_err(|error| JsError::new(&error))
}

fn from_text(text: &str) -> MemoView {
    let length = text.len();
    let chars = text.chars().count();
    let trailing_zeros = text.bytes().rev().take_while(|&b| b == 0).count();
    match Memo::from_str(text) {
        Ok(memo) => view(&MemoBytes::from(memo), length, chars, trailing_zeros),
        Err(_) => {
            // The last character boundary at or before byte 512. Byte 0 is always a boundary.
            let cut = (0..=MEMO_SIZE).rev().find(|&at| text.is_char_boundary(at)).unwrap_or(0);
            MemoView {
                cut_bytes: cut as u32,
                cut_chars: text[..cut].chars().count() as u32,
                ..rejected(length, chars, trailing_zeros)
            }
        }
    }
}

fn from_hex(hex: &str) -> Result<MemoView, String> {
    let digits: String = hex.split_whitespace().collect();
    let digits = digits.strip_prefix("0x").or_else(|| digits.strip_prefix("0X")).unwrap_or(&digits);
    if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Type the bytes in hex: the digits 0 to 9 and the letters a to f (or A to F).".into());
    }
    if digits.len() % 2 == 1 {
        return Err("Type two hex digits for each byte.".into());
    }
    let bytes = hex::decode(digits).map_err(|error| format!("The demo cannot read the hex: {error}."))?;
    let trailing_zeros = bytes.iter().rev().take_while(|&&b| b == 0).count();
    match MemoBytes::from_bytes(&bytes) {
        Ok(memo) => Ok(view(&memo, bytes.len(), 0, trailing_zeros)),
        Err(_) => Ok(MemoView { cut_bytes: MEMO_SIZE as u32, ..rejected(bytes.len(), 0, trailing_zeros) }),
    }
}

/// The facts about a memo of 512 bytes.
fn view(memo: &MemoBytes, length: usize, chars: usize, trailing_zeros: usize) -> MemoView {
    let all = memo.as_array();
    let first_byte = all[0];
    let kind = kind(all);
    // The crate strips the trailing zero bytes and decodes the rest as UTF-8.
    let (kind, text) = match Memo::try_from(memo) {
        Ok(Memo::Text(text)) => (kind, String::from(text)),
        Err(MemoError::InvalidUtf8(_)) => ("invalid-text", String::new()),
        _ => (kind, String::new()),
    };
    MemoView {
        bytes: hex::encode(all),
        length: length as u32,
        chars: chars as u32,
        rejected: false,
        cut_bytes: 0,
        cut_chars: 0,
        first_byte,
        kind: kind.into(),
        text,
        trailing_zeros: trailing_zeros as u32,
    }
}

/// The facts about the 512 bytes of a received memo. A text memo has its text and its length.
pub(crate) fn received(bytes: &[u8; MEMO_SIZE]) -> MemoView {
    let memo = MemoBytes::from_bytes(bytes).expect("512 bytes are a memo");
    let zeros = bytes.iter().rev().take_while(|&&b| b == 0).count();
    let shown = view(&memo, MEMO_SIZE, 0, zeros);
    if shown.kind == "text" {
        return MemoView { length: shown.text.len() as u32, chars: shown.text.chars().count() as u32, ..shown };
    }
    shown
}

fn rejected(length: usize, chars: usize, trailing_zeros: usize) -> MemoView {
    MemoView {
        bytes: String::new(),
        length: length as u32,
        chars: chars as u32,
        rejected: true,
        cut_bytes: 0,
        cut_chars: 0,
        first_byte: 0,
        kind: String::new(),
        text: String::new(),
        trailing_zeros: trailing_zeros as u32,
    }
}

/// The kind of a memo from its first byte, with the names of ZIP 302.
fn kind(memo: &[u8; MEMO_SIZE]) -> &'static str {
    match memo[0] {
        0x00..=0xF4 => "text",
        0xF5 => "arbitrary-f5",
        0xF6 if memo[1..].iter().all(|&b| b == 0) => "no-memo",
        0xFF => "arbitrary",
        _ => "reserved",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex_view(hex: &str) -> MemoView {
        from_hex(hex).unwrap()
    }

    #[test]
    fn text_is_padded_with_zero_bytes_to_512() {
        let memo = from_text("Hi");
        assert_eq!(memo.bytes.len(), 2 * MEMO_SIZE);
        assert!(memo.bytes.starts_with("4869"));
        assert!(memo.bytes[4..].bytes().all(|b| b == b'0'));
        assert_eq!((memo.length, memo.chars), (2, 2));
        assert_eq!(memo.kind, "text");
        assert_eq!(memo.text, "Hi");
    }

    #[test]
    fn multibyte_text_has_more_bytes_than_chars() {
        let memo = from_text("Café ☕ 日本 😀");
        assert_eq!(memo.chars, 11);
        // é is 2 bytes, ☕ is 3, each CJK character is 3, 😀 is 4.
        assert_eq!(memo.length, 4 + 1 + 1 + 3 + 1 + 6 + 1 + 4);
        assert_eq!(memo.text, "Café ☕ 日本 😀");
    }

    #[test]
    fn text_of_511_and_512_bytes_fits() {
        let memo = from_text(&format!("{}a", "é".repeat(255)));
        assert_eq!((memo.length, memo.chars, memo.rejected), (511, 256, false));
        assert!(memo.bytes.ends_with("6100"));

        let memo = from_text(&"é".repeat(256));
        assert_eq!((memo.length, memo.chars, memo.rejected), (512, 256, false));
        assert!(memo.bytes.ends_with("c3a9"));
    }

    #[test]
    fn text_of_513_bytes_is_rejected_with_a_cut_on_a_char_boundary() {
        // Byte 512 is the second byte of an é. Thus, the cut is at byte 511.
        let memo = from_text(&format!("a{}", "é".repeat(256)));
        assert_eq!((memo.length, memo.chars), (513, 257));
        assert!(memo.rejected);
        assert!(memo.bytes.is_empty());
        assert_eq!((memo.cut_bytes, memo.cut_chars), (511, 256));

        // A 4-byte emoji over the limit: 509 + 4 bytes. The cut is at byte 509.
        let memo = from_text(&format!("{}😀", "a".repeat(509)));
        assert_eq!((memo.length, memo.cut_bytes, memo.cut_chars), (513, 509, 509));
    }

    #[test]
    fn text_always_starts_with_a_text_byte() {
        for text in ["a", "é", "日", "😀", "\u{10FFFF}", "\0"] {
            let memo = from_text(text);
            assert!(memo.first_byte <= 0xF4, "{text:?}");
            assert_eq!(memo.kind, "text");
        }
    }

    #[test]
    fn empty_text_is_no_memo() {
        let memo = from_text("");
        assert_eq!(memo.kind, "no-memo");
        assert_eq!(memo.first_byte, 0xF6);
        assert!(memo.bytes.starts_with("f600"));
    }

    #[test]
    fn trailing_u0000_does_not_come_back() {
        let memo = from_text("Hello\0");
        assert_eq!(memo.length, 6);
        assert_eq!(memo.trailing_zeros, 1);
        assert_eq!(memo.text, "Hello");

        // A U+0000 inside the text comes back.
        let memo = from_text("a\0b");
        assert_eq!((memo.trailing_zeros, memo.text.as_str()), (0, "a\0b"));

        // Text of U+0000 only gives 512 zero bytes: a text memo with no text.
        let memo = from_text("\0\0");
        assert!(memo.bytes.bytes().all(|b| b == b'0'));
        assert_eq!((memo.kind.as_str(), memo.text.as_str()), ("text", ""));
    }

    #[test]
    fn first_byte_gives_the_zip_302_kind() {
        assert_eq!(hex_view("f6").kind, "no-memo");
        assert_eq!(hex_view("f6 00 00").kind, "no-memo");
        assert_eq!(hex_view("f601").kind, "reserved");
        assert_eq!(hex_view(&format!("f6{}01", "00".repeat(510))).kind, "reserved");
        assert_eq!(hex_view("f5 01 02").kind, "arbitrary-f5");
        assert_eq!(hex_view("ff 01 02").kind, "arbitrary");
        for byte in 0xF7..=0xFE {
            assert_eq!(hex_view(&format!("{byte:02x}")).kind, "reserved");
        }
        assert_eq!(hex_view("48 69").kind, "text");
        assert_eq!(hex_view("f4 8f bf bf").kind, "text");
    }

    #[test]
    fn invalid_utf8_under_f5_is_invalid_text() {
        let memo = hex_view("c3 28");
        assert_eq!((memo.first_byte, memo.kind.as_str()), (0xC3, "invalid-text"));
        assert!(memo.text.is_empty());
    }

    #[test]
    fn zero_bytes_are_an_empty_text_memo() {
        for hex in ["", "00", "0000"] {
            let memo = hex_view(hex);
            assert_eq!((memo.kind.as_str(), memo.text.as_str()), ("text", ""), "{hex:?}");
        }
    }

    #[test]
    fn hex_input_is_checked_and_limited() {
        assert_eq!(hex_view("0x4869").text, "Hi");
        assert_eq!(hex_view("0X4869").text, "Hi");
        assert_eq!(hex_view("48\n69").length, 2);
        assert!(from_hex("4g").is_err());
        assert!(from_hex("486").is_err());
        assert!(!hex_view(&"ff".repeat(512)).rejected);
        let memo = hex_view(&"ff".repeat(513));
        assert!(memo.rejected);
        assert_eq!((memo.length, memo.cut_bytes), (513, 512));
    }
}
