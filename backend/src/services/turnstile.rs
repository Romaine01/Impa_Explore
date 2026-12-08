use std::time::Duration;

use chrono::{DateTime, Utc};
use mongodb::IndexModel;
use mongodb::bson::{Document, doc};
use mongodb::options::IndexOptions;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::sync::OnceCell;

use crate::services::mongo;

static REPLAY_INDEX: OnceCell<()> = OnceCell::const_new();

#[derive(Debug, Deserialize)]
struct SiteverifyResponse {
    success: bool,
    hostname: Option<String>,
    action: Option<String>,
    challenge_ts: Option<String>,
}

pub async fn verify(token: &str, expected_action: &str) -> laravel::Result<bool> {
    if token.is_empty() || token.len() > 2048 {
        return Ok(false);
    }
    let secret = std::env::var("TURNSTILE_SECRET_KEY").map_err(|_| laravel::abort(503))?;
    if secret.trim().is_empty() {
        return Err(laravel::abort(503));
    }
    let endpoint = std::env::var("TURNSTILE_VERIFY_URL")
        .unwrap_or_else(|_| "https://challenges.cloudflare.com/turnstile/v0/siteverify".to_owned());
    let expected_hostname = std::env::var("TURNSTILE_EXPECTED_HOSTNAME")
        .ok()
        .filter(|value| !value.is_empty());
    if std::env::var("APP_ENV").ok().as_deref() == Some("production")
        && (expected_hostname.is_none()
            || matches!(
                secret.as_str(),
                "1x0000000000000000000000000000000AA"
                    | "2x0000000000000000000000000000000AA"
                    | "3x0000000000000000000000000000000AA"
            ))
    {
        return Err(laravel::abort(503));
    }
    if !check_siteverify(&endpoint, &secret, token, expected_action, expected_hostname.as_deref()).await? {
        return Ok(false);
    }
    remember_token(token).await
}

async fn check_siteverify(
    endpoint: &str,
    secret: &str,
    token: &str,
    expected_action: &str,
    expected_hostname: Option<&str>,
) -> laravel::Result<bool> {
    let response = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .map_err(|_| laravel::abort(503))?
        .post(endpoint)
        .form(&[("secret", secret), ("response", token)])
        .send()
        .await
        .map_err(|_| laravel::abort(503))?;
    if !response.status().is_success() {
        return Err(laravel::abort(503));
    }
    let result: SiteverifyResponse = response.json().await.map_err(|_| laravel::abort(503))?;
    Ok(acceptable(&result, expected_action, expected_hostname))
}

fn acceptable(result: &SiteverifyResponse, expected_action: &str, expected_hostname: Option<&str>) -> bool {
    if !result.success || result.action.as_deref() != Some(expected_action) {
        return false;
    }
    if expected_hostname.is_some_and(|hostname| result.hostname.as_deref() != Some(hostname)) {
        return false;
    }
    let Some(ts) = result.challenge_ts.as_deref() else {
        return false;
    };
    let Ok(created) = DateTime::parse_from_rfc3339(ts) else {
        return false;
    };
    let age = Utc::now().signed_duration_since(created);
    age.num_milliseconds() >= -30_000 && age.num_milliseconds() <= 300_000
}

async fn remember_token(token: &str) -> laravel::Result<bool> {
    let collection = mongo::database().await?.collection::<Document>("turnstile_redeemed");
    REPLAY_INDEX
        .get_or_try_init(|| async {
            collection
                .create_index(
                    IndexModel::builder()
                        .keys(doc! { "expires_at": 1 })
                        .options(IndexOptions::builder().expire_after(Duration::ZERO).build())
                        .build(),
                )
                .await
                .map_err(database_error)?;
            Ok::<(), laravel::Error>(())
        })
        .await?;
    remember_token_in(&collection, token).await
}

async fn remember_token_in(collection: &mongodb::Collection<Document>, token: &str) -> laravel::Result<bool> {
    let digest: String = Sha256::digest(token.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let expiry = mongodb::bson::DateTime::from_millis(mongodb::bson::DateTime::now().timestamp_millis() + 360_000);
    match collection
        .insert_one(doc! { "_id": digest, "expires_at": expiry })
        .await
    {
        Ok(_) => Ok(true),
        Err(error) if error.to_string().contains("E11000") => Ok(false),
        Err(error) => Err(database_error(error)),
    }
}

fn database_error(error: mongodb::error::Error) -> laravel::Error {
    tracing::error!(%error, "Turnstile replay store failed");
    laravel::abort(503)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    fn response(success: bool, action: &str, hostname: &str, age_seconds: i64) -> SiteverifyResponse {
        SiteverifyResponse {
            success,
            action: Some(action.into()),
            hostname: Some(hostname.into()),
            challenge_ts: Some((Utc::now() - chrono::Duration::seconds(age_seconds)).to_rfc3339()),
        }
    }

    #[test]
    fn rejects_expired_wrong_action_wrong_hostname_and_failed_challenges() {
        assert!(acceptable(
            &response(true, "register", "localhost", 20),
            "register",
            Some("localhost")
        ));
        assert!(!acceptable(
            &response(false, "register", "localhost", 20),
            "register",
            Some("localhost")
        ));
        assert!(!acceptable(
            &response(true, "login", "localhost", 20),
            "register",
            Some("localhost")
        ));
        assert!(!acceptable(
            &response(true, "register", "elsewhere.test", 20),
            "register",
            Some("localhost")
        ));
        assert!(!acceptable(
            &response(true, "register", "localhost", 301),
            "register",
            Some("localhost")
        ));
        assert!(!acceptable(
            &response(true, "register", "localhost", -40),
            "register",
            Some("localhost")
        ));
    }

    fn mock_siteverify(body: String) -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = format!("http://{}/siteverify", listener.local_addr().unwrap());
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut bytes = [0_u8; 8192];
            let length = stream.read(&mut bytes).unwrap();
            let request = String::from_utf8_lossy(&bytes[..length]).to_string();
            let reply = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(reply.as_bytes()).unwrap();
            request
        });
        (endpoint, handle)
    }

    #[tokio::test]
    async fn checks_mocked_siteverify_success_and_failure_responses() {
        let ts = Utc::now().to_rfc3339();
        let (endpoint, request) = mock_siteverify(format!(
            r#"{{"success":true,"hostname":"localhost","action":"register","challenge_ts":"{ts}"}}"#
        ));
        assert!(
            check_siteverify(&endpoint, "test-secret", "valid-token", "register", Some("localhost"))
                .await
                .unwrap()
        );
        let request = request.join().unwrap();
        assert!(request.contains("secret=test-secret") && request.contains("response=valid-token"));

        let (endpoint, request) = mock_siteverify(format!(
            r#"{{"success":false,"hostname":"localhost","action":"register","challenge_ts":"{ts}"}}"#
        ));
        assert!(
            !check_siteverify(&endpoint, "test-secret", "expired-token", "register", Some("localhost"))
                .await
                .unwrap()
        );
        request.join().unwrap();

        let (endpoint, request) = mock_siteverify("not-json".into());
        assert!(
            check_siteverify(&endpoint, "test-secret", "token", "register", Some("localhost"))
                .await
                .is_err()
        );
        request.join().unwrap();
    }

    #[tokio::test]
    #[ignore = "requires MONGODB_TEST_URI"]
    async fn rejects_reused_turnstile_tokens_in_mongodb() {
        let uri = std::env::var("MONGODB_TEST_URI").expect("set MONGODB_TEST_URI");
        let client = mongodb::Client::with_uri_str(uri).await.unwrap();
        let name = format!("impa_turnstile_test_{}", mongodb::bson::oid::ObjectId::new().to_hex());
        let db = client.database(&name);
        let collection = db.collection::<Document>("turnstile_redeemed");
        assert!(remember_token_in(&collection, "same-token").await.unwrap());
        assert!(!remember_token_in(&collection, "same-token").await.unwrap());
        db.drop().await.unwrap();
    }
}
