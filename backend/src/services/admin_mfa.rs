use base64::Engine;
use hmac::{Hmac, KeyInit, Mac};
use mongodb::bson::{Document, doc};
use sha1::Sha1;
use sha2::{Digest, Sha256};

use crate::services::mongo;

type HmacSha1 = Hmac<Sha1>;
const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

fn db_error(error: mongodb::error::Error) -> laravel::Error {
    tracing::error!(%error, "Admin MFA database operation failed");
    laravel::abort(503)
}

fn hash_code(code: &str) -> String {
    let digest = Sha256::digest(code.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn encode_base32(bytes: &[u8]) -> String {
    let mut result = String::new();
    let mut buffer = 0u32;
    let mut bits = 0usize;
    for &byte in bytes {
        buffer = (buffer << 8) | u32::from(byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            result.push(ALPHABET[((buffer >> bits) & 31) as usize] as char);
        }
    }
    if bits > 0 {
        result.push(ALPHABET[((buffer << (5 - bits)) & 31) as usize] as char);
    }
    result
}

fn decode_base32(text: &str) -> Option<Vec<u8>> {
    let mut result = Vec::new();
    let mut buffer = 0u32;
    let mut bits = 0usize;
    for byte in text.bytes() {
        let value = ALPHABET.iter().position(|letter| *letter == byte)? as u32;
        buffer = (buffer << 5) | value;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            result.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    Some(result)
}

fn code_at(secret: &[u8], step: i64) -> Option<u32> {
    let mut mac = <HmacSha1 as KeyInit>::new_from_slice(secret).ok()?;
    mac.update(&(step as u64).to_be_bytes());
    let digest = mac.finalize().into_bytes();
    let offset = (digest[19] & 0x0f) as usize;
    let binary = (u32::from(digest[offset] & 0x7f) << 24)
        | (u32::from(digest[offset + 1]) << 16)
        | (u32::from(digest[offset + 2]) << 8)
        | u32::from(digest[offset + 3]);
    Some(binary % 1_000_000)
}

fn accepted_step(secret: &str, code: &str, now: i64) -> Option<i64> {
    if code.len() != 6 || !code.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let raw = decode_base32(secret)?;
    let expected = code.parse::<u32>().ok()?;
    let current = now.div_euclid(30);
    for step in [current, current - 1, current + 1] {
        if code_at(&raw, step) == Some(expected) {
            return Some(step);
        }
    }
    None
}

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

async fn audit(account_id: &str, event: &str) {
    let Ok(db) = mongo::database().await else { return };
    if let Err(error) = db
        .collection::<Document>("admin_mfa_audit")
        .insert_one(doc! {
            "account_id": account_id, "event": event, "created_at": mongodb::bson::DateTime::now()
        })
        .await
    {
        tracing::warn!(%error, "Could not record Admin MFA audit event");
    }
}

pub async fn enrolled(account_id: &str) -> laravel::Result<bool> {
    let record = mongo::database()
        .await?
        .collection::<Document>("admin_mfa")
        .find_one(doc! { "_id": account_id, "enabled": true })
        .await
        .map_err(db_error)?;
    Ok(record.is_some())
}

pub async fn begin_enrollment(account_id: &str, email: &str) -> laravel::Result<(String, String)> {
    if enrolled(account_id).await? {
        return Err(laravel::abort(409));
    }
    let mut bytes = [0u8; 20];
    getrandom::fill(&mut bytes).map_err(|_| laravel::abort(503))?;
    let secret = encode_base32(&bytes);
    let encrypted = laravel::crypt::encrypt_string(&secret)?;
    let expiry = now() + 600;
    mongo::database()
        .await?
        .collection::<Document>("admin_mfa")
        .update_one(
            doc! { "_id": account_id, "enabled": { "$ne": true } },
            doc! {
                "$set": { "pending_secret": encrypted, "pending_expires": expiry, "enabled": false }
            },
        )
        .upsert(true)
        .await
        .map_err(db_error)?;
    audit(account_id, "enrollment_started").await;
    let uri = format!(
        "otpauth://totp/ImpaExplore:{}?secret={secret}&issuer=ImpaExplore&algorithm=SHA1&digits=6&period=30",
        url::form_urlencoded::byte_serialize(email.as_bytes()).collect::<String>()
    );
    Ok((secret, uri))
}

pub async fn cancel_enrollment(account_id: &str) -> laravel::Result<()> {
    mongo::database()
        .await?
        .collection::<Document>("admin_mfa")
        .update_one(
            doc! { "_id": account_id, "enabled": false },
            doc! {
                "$unset": { "pending_secret": "", "pending_expires": "" }
            },
        )
        .await
        .map_err(db_error)?;
    audit(account_id, "enrollment_cancelled").await;
    Ok(())
}

pub async fn confirm_enrollment(account_id: &str, code: &str) -> laravel::Result<Option<Vec<String>>> {
    let collection = mongo::database().await?.collection::<Document>("admin_mfa");
    let Some(record) = collection
        .find_one(doc! { "_id": account_id, "enabled": false, "pending_expires": { "$gt": now() } })
        .await
        .map_err(db_error)?
    else {
        return Ok(None);
    };
    let encrypted = record.get_str("pending_secret").map_err(|_| laravel::abort(503))?;
    let secret = laravel::crypt::decrypt_string(encrypted)?;
    let Some(step) = accepted_step(&secret, code, now()) else {
        return Ok(None);
    };
    let mut codes = Vec::with_capacity(8);
    let mut hashes = Vec::with_capacity(8);
    for _ in 0..8 {
        let mut bytes = [0u8; 16];
        getrandom::fill(&mut bytes).map_err(|_| laravel::abort(503))?;
        let code = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes);
        hashes.push(hash_code(&code));
        codes.push(code);
    }
    let result = collection.update_one(doc! { "_id": account_id, "enabled": false, "pending_secret": encrypted, "pending_expires": { "$gt": now() } }, doc! {
        "$set": { "enabled": true, "secret": encrypted, "last_step": step, "recovery_hashes": hashes, "generation": mongodb::bson::oid::ObjectId::new().to_hex() },
        "$unset": { "pending_secret": "", "pending_expires": "" }
    }).await.map_err(db_error)?;
    if result.modified_count != 1 {
        return Ok(None);
    }
    audit(account_id, "enrollment_completed").await;
    Ok(Some(codes))
}

pub async fn verify_code(account_id: &str, code: &str) -> laravel::Result<bool> {
    let collection = mongo::database().await?.collection::<Document>("admin_mfa");
    let Some(record) = collection
        .find_one(doc! { "_id": account_id, "enabled": true })
        .await
        .map_err(db_error)?
    else {
        return Ok(false);
    };
    let secret = laravel::crypt::decrypt_string(record.get_str("secret").map_err(|_| laravel::abort(503))?)?;
    let Some(step) = accepted_step(&secret, code, now()) else {
        return Ok(false);
    };
    let result = collection
        .update_one(
            doc! { "_id": account_id, "enabled": true, "last_step": { "$lt": step } },
            doc! {
                "$set": { "last_step": step }
            },
        )
        .await
        .map_err(db_error)?;
    if result.modified_count == 1 {
        audit(account_id, "totp_accepted").await;
    }
    Ok(result.modified_count == 1)
}

pub async fn use_recovery(account_id: &str, code: &str) -> laravel::Result<bool> {
    if code.len() != 22
        || !code
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    {
        return Ok(false);
    }
    let hash = hash_code(code);
    let result = mongo::database()
        .await?
        .collection::<Document>("admin_mfa")
        .update_one(
            doc! { "_id": account_id, "enabled": true, "recovery_hashes": &hash },
            doc! {
                "$pull": { "recovery_hashes": &hash }
            },
        )
        .await
        .map_err(db_error)?;
    if result.modified_count == 1 {
        audit(account_id, "recovery_used").await;
    }
    Ok(result.modified_count == 1)
}

pub async fn generation(account_id: &str) -> laravel::Result<Option<String>> {
    let record = mongo::database()
        .await?
        .collection::<Document>("admin_mfa")
        .find_one(doc! { "_id": account_id, "enabled": true })
        .await
        .map_err(db_error)?;
    Ok(record.and_then(|item| item.get_str("generation").ok().map(str::to_owned)))
}

pub async fn revoke_sessions(account_id: &str) -> laravel::Result<()> {
    let generation = mongodb::bson::oid::ObjectId::new().to_hex();
    mongo::database()
        .await?
        .collection::<Document>("admin_mfa")
        .update_one(
            doc! { "_id": account_id, "enabled": true },
            doc! {
                "$set": { "generation": generation }
            },
        )
        .await
        .map_err(db_error)?;
    audit(account_id, "sessions_revoked").await;
    Ok(())
}

pub async fn regenerate_recovery(account_id: &str) -> laravel::Result<Vec<String>> {
    let mut codes = Vec::with_capacity(8);
    let mut hashes = Vec::with_capacity(8);
    for _ in 0..8 {
        let mut bytes = [0u8; 16];
        getrandom::fill(&mut bytes).map_err(|_| laravel::abort(503))?;
        let code = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes);
        hashes.push(hash_code(&code));
        codes.push(code);
    }
    let result = mongo::database()
        .await?
        .collection::<Document>("admin_mfa")
        .update_one(
            doc! { "_id": account_id, "enabled": true },
            doc! {
                "$set": { "recovery_hashes": hashes }
            },
        )
        .await
        .map_err(db_error)?;
    if result.modified_count != 1 {
        return Err(laravel::abort(403));
    }
    audit(account_id, "recovery_regenerated").await;
    Ok(codes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc_6238_sha1_vectors_and_replay_window() {
        let key = b"12345678901234567890";
        assert_eq!(code_at(key, 59 / 30), Some(287082));
        assert_eq!(code_at(key, 1111111109 / 30), Some(81804));
        let encoded = encode_base32(key);
        assert_eq!(decode_base32(&encoded).as_deref(), Some(key.as_slice()));
        assert_eq!(accepted_step(&encoded, "287082", 59), Some(1));
        assert_eq!(accepted_step(&encoded, "287082", 150), None);
    }
}
