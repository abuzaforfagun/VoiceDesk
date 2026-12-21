use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

const TOLERANCE_SECS: i64 = 30 * 60;

/// Verify an `ElevenLabs-Signature: t=<unix>,v0=<hex hmac>` header over `"{t}.{body}"`.
pub fn verify_webhook_signature(secret: &str, header: &str, body: &[u8], now_unix: i64) -> bool {
    let mut timestamp = None;
    let mut signature = None;
    for part in header.split(',') {
        match part.trim().split_once('=') {
            Some(("t", v)) => timestamp = Some(v),
            Some(("v0", v)) => signature = Some(v),
            _ => {}
        }
    }
    let (Some(t), Some(sig)) = (timestamp, signature) else { return false };
    let Ok(ts) = t.parse::<i64>() else { return false };
    if (now_unix - ts).abs() > TOLERANCE_SECS {
        return false;
    }
    let Ok(expected) = hex::decode(sig) else { return false };
    let Ok(mut mac) = <Hmac<Sha256> as KeyInit>::new_from_slice(secret.as_bytes()) else { return false };
    mac.update(t.as_bytes());
    mac.update(b".");
    mac.update(body);
    mac.verify_slice(&expected).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sign(secret: &str, t: i64, body: &str) -> String {
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(format!("{t}.{body}").as_bytes());
        format!("t={t},v0={}", hex::encode(mac.finalize().into_bytes()))
    }

    #[test]
    fn accepts_valid_and_rejects_tampered_or_stale() {
        let h = sign("s3cret", 1000, "{\"a\":1}");
        assert!(verify_webhook_signature("s3cret", &h, b"{\"a\":1}", 1010));
        assert!(!verify_webhook_signature("s3cret", &h, b"{\"a\":2}", 1010));
        assert!(!verify_webhook_signature("other", &h, b"{\"a\":1}", 1010));
        assert!(!verify_webhook_signature("s3cret", &h, b"{\"a\":1}", 1000 + 3600));
    }
}
