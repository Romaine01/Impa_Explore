use std::time::Duration;

use sha1::{Digest, Sha1};

pub async fn breached(password: &str) -> laravel::Result<bool> {
    let hash: String = Sha1::digest(password.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect();
    let (prefix, suffix) = hash.split_at(5);
    let base =
        std::env::var("PWNED_PASSWORDS_BASE_URL").unwrap_or_else(|_| "https://api.pwnedpasswords.com/range".into());
    lookup_range(&base, prefix, suffix).await
}

async fn lookup_range(base: &str, prefix: &str, suffix: &str) -> laravel::Result<bool> {
    let response = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .map_err(|_| laravel::abort(503))?
        .get(format!("{}/{prefix}", base.trim_end_matches('/')))
        .header("Add-Padding", "true")
        .header("User-Agent", "ImpaExplore-password-screen/1.0")
        .send()
        .await
        .map_err(|_| laravel::abort(503))?;
    if !response.status().is_success() {
        return Err(laravel::abort(503));
    }
    let body = response.text().await.map_err(|_| laravel::abort(503))?;
    Ok(matches_suffix(&body, suffix))
}

fn matches_suffix(body: &str, suffix: &str) -> bool {
    body.lines()
        .filter_map(|line| line.trim().split_once(':'))
        .any(|(candidate, count)| {
            candidate.eq_ignore_ascii_case(suffix) && count.trim().parse::<u64>().is_ok_and(|n| n > 0)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    #[test]
    fn accepts_only_nonzero_exact_hash_suffixes() {
        assert!(matches_suffix("ABC:10\r\nDEF:0\r\n", "abc"));
        assert!(!matches_suffix("ABC:10\r\nDEF:0\r\n", "def"));
        assert!(!matches_suffix("ABC:10\r\nDEF:0\r\n", "ab"));
    }

    #[tokio::test]
    async fn sends_only_a_hash_prefix_to_the_mock_breach_service() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let hash: String = Sha1::digest(b"password")
            .iter()
            .map(|byte| format!("{byte:02X}"))
            .collect();
        let (prefix, suffix) = hash.split_at(5);
        let response_body = format!("{suffix}:42\r\n");
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut bytes = [0_u8; 4096];
            let length = stream.read(&mut bytes).unwrap();
            let request = String::from_utf8_lossy(&bytes[..length]).to_string();
            let reply = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response_body}",
                response_body.len()
            );
            stream.write_all(reply.as_bytes()).unwrap();
            request
        });
        assert!(lookup_range(&base, prefix, suffix).await.unwrap());
        let request = handle.join().unwrap();
        assert!(request.contains(&format!("GET /{prefix}")));
        assert!(!request.contains(&hash) && !request.contains("response=password"));
    }
}
