use chrono::{NaiveDate, Utc};
use url::Url;

pub const MAX_IMAGE_BYTES: usize = 5 * 1024 * 1024;

pub fn valid_name(value: &str) -> bool {
    let value = value.trim();
    (2..=100).contains(&value.chars().count())
        && value.chars().next().is_some_and(char::is_alphabetic)
        && value
            .chars()
            .all(|ch| ch.is_alphabetic() || matches!(ch, ' ' | '.' | '\'' | '-'))
}

pub fn normalize_ph_mobile(value: &str) -> Option<String> {
    let compact: String = value
        .chars()
        .filter(|ch| !matches!(ch, ' ' | '-' | '(' | ')'))
        .collect();
    let national = compact
        .strip_prefix("+63")
        .or_else(|| compact.strip_prefix("63"))
        .or_else(|| compact.strip_prefix('0'))
        .unwrap_or(&compact);
    if national.len() == 10 && national.starts_with('9') && national.bytes().all(|byte| byte.is_ascii_digit()) {
        Some(format!("+63{national}"))
    } else {
        None
    }
}

pub fn valid_address(value: &str) -> bool {
    let length = value.trim().chars().count();
    (5..=255).contains(&length) && !value.chars().any(char::is_control)
}

pub fn valid_https_url(value: &str) -> bool {
    Url::parse(value).is_ok_and(|url| {
        url.scheme() == "https" && url.host_str().is_some() && url.username().is_empty() && url.password().is_none()
    })
}

pub fn valid_messenger_url(value: &str) -> bool {
    if !valid_https_url(value) {
        return false;
    }
    Url::parse(value)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
        .is_some_and(|host| {
            matches!(
                host.as_str(),
                "m.me" | "messenger.com" | "www.messenger.com" | "facebook.com" | "www.facebook.com"
            )
        })
}

pub fn normalize_philippine_mobile(value: &str) -> Option<String> {
    let compact = value.replace([' ', '(', ')', '-'], "");
    let national = compact
        .strip_prefix("+63")
        .or_else(|| compact.strip_prefix("63"))
        .or_else(|| compact.strip_prefix('0'))
        .unwrap_or(&compact);
    if national.len() == 10 && national.starts_with('9') && national.chars().all(|character| character.is_ascii_digit())
    {
        Some(format!("+63{national}"))
    } else {
        None
    }
}

pub fn valid_booking_date(value: &str) -> bool {
    if value.len() != 10 {
        return false;
    }
    let Ok(date) = NaiveDate::parse_from_str(value, "%Y-%m-%d") else {
        return false;
    };
    let today_ph = (Utc::now() + chrono::Duration::hours(8)).date_naive();
    date >= today_ph
}

pub fn valid_participants(value: u32) -> bool {
    (1..=100).contains(&value)
}

pub fn valid_price(value: &str) -> bool {
    let mut parts = value.split('.');
    let Some(whole) = parts.next() else { return false };
    let fraction = parts.next();
    if parts.next().is_some() || whole.is_empty() || whole.len() > 7 || !whole.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    if whole.len() > 1 && whole.starts_with('0') {
        return false;
    }
    fraction.is_none_or(|fraction| {
        !fraction.is_empty() && fraction.len() <= 2 && fraction.bytes().all(|b| b.is_ascii_digit())
    })
}

pub fn valid_special_requests(value: &str) -> bool {
    value.chars().count() <= 1000
        && !value
            .chars()
            .any(|ch| ch.is_control() && !matches!(ch, '\n' | '\r' | '\t'))
}

pub fn image_content_type(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() > MAX_IMAGE_BYTES {
        return None;
    }
    if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        return Some("image/jpeg");
    }
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
        return Some("image/png");
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some("image/gif");
    }
    if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        return Some("image/webp");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_names_phones_and_malicious_text() {
        assert!(valid_name("María Dela Cruz"));
        assert!(!valid_name("<script>alert(1)</script>"));
        assert_eq!(normalize_ph_mobile("0917 123 4567").as_deref(), Some("+639171234567"));
        assert_eq!(
            normalize_ph_mobile("+63 917 123 4567").as_deref(),
            Some("+639171234567")
        );
        assert_eq!(normalize_ph_mobile("08171234567"), None);
        assert!(!valid_address("A\0Street"));
        assert!(!valid_special_requests("hello\0world"));
    }

    #[test]
    fn validates_dates_numbers_and_urls() {
        assert!(!valid_booking_date("2024-02-30"));
        assert!(!valid_booking_date("2020-01-01"));
        assert!(valid_participants(1) && valid_participants(100));
        assert!(!valid_participants(0) && !valid_participants(101));
        assert!(valid_price("0") && valid_price("1234.50"));
        assert!(!valid_price("-1") && !valid_price("1.234") && !valid_price("1e9"));
        assert!(valid_https_url("https://example.com/guide"));
        assert!(valid_messenger_url("https://m.me/example"));
        assert!(!valid_messenger_url("https://messenger.com.evil.example/chat"));
        assert!(!valid_https_url("javascript:alert(1)") && !valid_https_url("http://example.com"));
    }

    #[test]
    fn checks_image_content_and_five_megabyte_limit() {
        assert_eq!(
            image_content_type(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]),
            Some("image/png")
        );
        assert_eq!(image_content_type(b"<svg onload=alert(1)>"), None);
        let mut oversized = vec![0_u8; MAX_IMAGE_BYTES + 1];
        oversized[..3].copy_from_slice(&[0xff, 0xd8, 0xff]);
        assert_eq!(image_content_type(&oversized), None);
    }
}
