//! Payment links: a ZIP 321 payment request URI and its QR code.
//!
//! The `zip321` crate writes the URI. It encodes the memo as base64url and escapes the
//! label and the message. It refuses a memo to a transparent address.

use wasm_bindgen::prelude::*;
use zcash_address::ZcashAddress;
use zcash_protocol::{memo::MemoBytes, value::Zatoshis};
use zip321::{Payment, TransactionRequest};

/// A payment request: the URI and the QR code of the URI as SVG.
#[derive(Debug)]
#[wasm_bindgen(getter_with_clone)]
pub struct PaymentLink {
    pub uri: String,
    /// The QR code of the URI. It is empty when the URI is too long for a QR code.
    pub qr_svg: String,
    pub memo_length: u32,
}

/// Makes a ZIP 321 URI for one payment. Empty fields stay out of the URI.
#[wasm_bindgen]
pub fn payment_link(
    address: &str,
    amount: &str,
    memo: &str,
    label: &str,
    message: &str,
) -> Result<PaymentLink, JsError> {
    build(address, amount, memo, label, message).map_err(|error| JsError::new(&error))
}

/// Makes a ZIP 321 URI for a batch of payments. Each row is one payment.
/// The three slices must have the same length.
#[wasm_bindgen]
pub fn batch_payment_link(
    addresses: Vec<String>,
    amounts: Vec<String>,
    memos: Vec<String>,
) -> Result<PaymentLink, JsError> {
    build_batch(&addresses, &amounts, &memos).map_err(|error| JsError::new(&error))
}

/// Parses a ZEC amount with 8 decimal places or fewer into zatoshis.
fn parse_zec(amount: &str) -> Result<Zatoshis, String> {
    const BAD: &str = "Type the amount in ZEC, for example 0.25. Use 8 decimal places or fewer.";
    let (whole, fraction) = amount.split_once('.').unwrap_or((amount, ""));
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if whole.is_empty() || fraction.len() > 8 || !digits(whole) || !digits(fraction) || whole.len() > 8 {
        return Err(BAD.into());
    }
    let zatoshis = whole.parse::<u64>().map_err(|_| BAD)? * 100_000_000
        + format!("{fraction:0<8}").parse::<u64>().map_err(|_| BAD)?;
    Zatoshis::from_u64(zatoshis).map_err(|_| "The amount is more than the supply of ZEC.".into())
}

fn some(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

fn make_payment(address: &str, amount: &str, memo: &str, label: &str, message: &str) -> Result<Payment, String> {
    let recipient = ZcashAddress::try_from_encoded(address.trim())
        .map_err(|_| "The address is not a valid Zcash address.".to_string())?;
    let amount = some(amount).map(|amount| parse_zec(&amount)).transpose()?;
    let memo_length = memo.len() as u32;
    let memo = (!memo.is_empty())
        .then(|| MemoBytes::from_bytes(memo.as_bytes()))
        .transpose()
        .map_err(|_| format!("The memo is {memo_length} bytes. The limit is 512 bytes."))?;

    Payment::new(recipient, amount, memo, some(label), some(message), vec![])
        .map_err(|_| "A payment to a transparent address has no memo. Clear the memo, or use a shielded address.".to_string())
}

fn build(address: &str, amount: &str, memo: &str, label: &str, message: &str) -> Result<PaymentLink, String> {
    let memo_length = memo.len() as u32;
    let payment = make_payment(address, amount, memo, label, message)?;
    let uri = TransactionRequest::new(vec![payment])
        .map_err(|error| format!("The demo cannot make the request: {error}."))?
        .to_uri();
    let qr_svg = crate::qr_svg(&uri).unwrap_or_default();

    Ok(PaymentLink { uri, qr_svg, memo_length })
}

fn build_batch(addresses: &[String], amounts: &[String], memos: &[String]) -> Result<PaymentLink, String> {
    if addresses.is_empty() {
        return Err("Add at least one row.".to_string());
    }
    if addresses.len() != amounts.len() || addresses.len() != memos.len() {
        return Err("Each row needs an address, an amount and a memo.".to_string());
    }

    let mut payments = Vec::with_capacity(addresses.len());
    let mut memo_length = 0u32;
    for (i, ((address, amount), memo)) in addresses.iter().zip(amounts.iter()).zip(memos.iter()).enumerate() {
        if amount.trim().is_empty() {
            return Err(format!("Row {}: Type the amount.", i + 1));
        }
        let payment = make_payment(address, amount, memo, "", "")
            .map_err(|error| format!("Row {}: {}", i + 1, error))?;
        memo_length += memo.len() as u32;
        payments.push(payment);
    }

    let uri = TransactionRequest::new(payments)
        .map_err(|error| format!("The demo cannot make the request: {error}."))?
        .to_uri();
    let qr_svg = crate::qr_svg(&uri).unwrap_or_default();

    Ok(PaymentLink { uri, qr_svg, memo_length })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHOP: &str = "u1pg2aaph7jp8rpf6yhsza25722sg5fcn3vaca6ze27hqjw7jvvhhuxkpcg0ge9xh6drsgdkda8qjq5chpehkcpxf87rnjryjqwymdheptpvnljqqrjqzjwkc2ma6hcq666kgwfytxwac8eyex6ndgr6ezte66706e3vaqrd25dzvzkc69kw0jgywtd0cmq52q5lkw6uh7hyvzjse8ksx";

    #[test]
    fn amounts_parse_to_zatoshis() {
        assert_eq!(parse_zec("1").unwrap().into_u64(), 100_000_000);
        assert_eq!(parse_zec("0.25").unwrap().into_u64(), 25_000_000);
        assert_eq!(parse_zec("0.00000001").unwrap().into_u64(), 1);
        assert!(parse_zec("0.000000001").is_err());
        assert!(parse_zec(".5").is_err());
        assert!(parse_zec("1,5").is_err());
        assert!(parse_zec("21000001").is_err());
    }

    #[test]
    fn uri_round_trips() {
        let link = build(SHOP, "0.25", "Order 1042", "Coffee shop", "Two coffees").unwrap();
        let request = TransactionRequest::from_uri(&link.uri).unwrap();
        let payment = &request.payments()[&0];
        assert_eq!(payment.amount().unwrap().into_u64(), 25_000_000);
        assert_eq!(payment.label().unwrap(), "Coffee shop");
        assert_eq!(payment.message().unwrap(), "Two coffees");
        assert_eq!(&payment.memo().unwrap().as_slice()[..10], b"Order 1042");
        assert!(link.qr_svg.starts_with("<?xml"));
    }

    #[test]
    fn empty_fields_stay_out() {
        let link = build(SHOP, "", "", "", "").unwrap();
        assert_eq!(link.uri, format!("zcash:{SHOP}"));
    }

    #[test]
    fn bad_input_fails() {
        assert!(build("zcash", "1", "", "", "").is_err());
        assert!(build(SHOP, "0.1.2", "", "", "").is_err());
        assert!(build(SHOP, "1", &"x".repeat(513), "", "").is_err());
        assert!(build("t1Hsc1LR8yKnbbe3twRp88p6vFfC5t7DLbs", "1", "hello", "", "").is_err());
    }

    #[test]
    fn batch_uri_has_many_payments() {
        let addresses = vec![SHOP.to_string(), SHOP.to_string(), SHOP.to_string()];
        let amounts = vec!["0.1".to_string(), "0.2".to_string(), "0.3".to_string()];
        let memos = vec!["Payment 1".to_string(), "Payment 2".to_string(), "Payment 3".to_string()];
        let link = build_batch(&addresses, &amounts, &memos).unwrap();
        let request = TransactionRequest::from_uri(&link.uri).unwrap();
        assert_eq!(request.payments().len(), 3);
        for (i, zatoshis) in [10_000_000u64, 20_000_000, 30_000_000].iter().enumerate() {
            let payment = &request.payments()[&i];
            assert_eq!(payment.amount().unwrap().into_u64(), *zatoshis);
            assert!(payment.memo().unwrap().as_slice().starts_with(format!("Payment {}", i + 1).as_bytes()));
        }
        assert!(link.qr_svg.starts_with("<?xml"));
    }

    #[test]
    fn long_batch_keeps_the_uri_and_drops_the_qr_code() {
        let rows = |n: usize| (vec![SHOP.to_string(); n], vec!["1".to_string(); n], vec!["x".to_string(); n]);
        let (a, b, c) = rows(11);
        assert!(build_batch(&a, &b, &c).unwrap().qr_svg.starts_with("<?xml"));
        let (a, b, c) = rows(12);
        let link = build_batch(&a, &b, &c).unwrap();
        assert!(link.qr_svg.is_empty());
        assert_eq!(TransactionRequest::from_uri(&link.uri).unwrap().payments().len(), 12);
    }

    #[test]
    fn batch_rejects_empty_amount() {
        let addresses = vec![SHOP.to_string(), SHOP.to_string()];
        let amounts = vec!["0.1".to_string(), " ".to_string()];
        let memos = vec!["a".to_string(), "b".to_string()];
        match build_batch(&addresses, &amounts, &memos) {
            Err(error) => assert!(error.starts_with("Row 2:")),
            Ok(_) => panic!("expected an error"),
        }
    }

    #[test]
    fn batch_rejects_empty() {
        assert!(build_batch(&[], &[], &[]).is_err());
    }

    #[test]
    fn batch_rejects_mismatched_lengths() {
        let addresses = vec![SHOP.to_string()];
        let amounts = vec!["0.1".to_string(), "0.2".to_string()];
        let memos = vec!["one".to_string()];
        assert!(build_batch(&addresses, &amounts, &memos).is_err());
    }

    #[test]
    fn batch_names_bad_row() {
        let addresses = vec![SHOP.to_string(), "not-an-address".to_string()];
        let amounts = vec!["0.1".to_string(), "0.2".to_string()];
        let memos = vec!["ok".to_string(), "bad".to_string()];
        let error = build_batch(&addresses, &amounts, &memos).unwrap_err();
        assert!(error.starts_with("Row 2:"));
    }
}
