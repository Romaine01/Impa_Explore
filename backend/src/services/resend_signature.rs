use base64::{Engine, engine::general_purpose::STANDARD};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use std::time::{SystemTime, UNIX_EPOCH};

type HmacSha256 = Hmac<Sha256>;

pub fn verify(secret: &str, id: &str, timestamp: &str, signatures: &str, body: &str) -> bool {
    let Ok(sent_at) = timestamp.parse::<i64>() else {
        return false;
    };
    let Ok(now) = SystemTime::now().duration_since(UNIX_EPOCH) else {
        return false;
    };
    if (now.as_secs() as i64 - sent_at).abs() > 300 {
        return false;
    }
    let Some(encoded_secret) = secret.strip_prefix("whsec_") else {
        return false;
    };
    let Ok(secret) = STANDARD.decode(encoded_secret) else {
        return false;
    };
    let signed = format!("{id}.{timestamp}.{body}");
    signatures.split_whitespace().any(|part| {
        let Some(encoded) = part.strip_prefix("v1,") else {
            return false;
        };
        let Ok(signature) = STANDARD.decode(encoded) else {
            return false;
        };
        let Ok(mut mac) = HmacSha256::new_from_slice(&secret) else {
            return false;
        };
        mac.update(signed.as_bytes());
        mac.verify_slice(&signature).is_ok()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_tampered_and_expired_webhook_events() {
        let secret = STANDARD.encode(b"signing-secret");
        let secret = format!("whsec_{secret}");
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
            .to_string();
        let body = r#"{"type":"email.delivered","data":{"email_id":"email_1"}}"#;
        let mut mac = HmacSha256::new_from_slice(b"signing-secret").unwrap();
        mac.update(format!("msg_1.{timestamp}.{body}").as_bytes());
        let signature = format!("v1,{}", STANDARD.encode(mac.finalize().into_bytes()));
        assert!(verify(&secret, "msg_1", &timestamp, &signature, body));
        assert!(!verify(&secret, "msg_1", &timestamp, &signature, "{}"));
        assert!(!verify(&secret, "msg_2", &timestamp, &signature, body));
        assert!(!verify(&secret, "msg_1", "1", &signature, body));
    }
}
