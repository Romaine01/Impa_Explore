use laravel::mail::{Email, SentMessage, Transport};
use mongodb::bson::{Bson, Document, doc};
use mongodb::options::ReturnDocument;
use resend_rs::Resend;
use resend_rs::types::CreateEmailBaseOptions;
use serde::{Deserialize, Serialize};

use std::sync::atomic::{AtomicBool, Ordering};

use crate::services::mongo;

const MAX_ATTEMPTS: i32 = 6;
static AUTO_DELIVER: AtomicBool = AtomicBool::new(true);

pub fn disable_auto_deliver() {
    AUTO_DELIVER.store(false, Ordering::SeqCst);
}

fn auto_deliver_enabled() -> bool {
    AUTO_DELIVER.load(Ordering::SeqCst)
        && std::env::var("APP_ENV").ok().as_deref() != Some("testing")
        && std::env::var("RESEND_AUTO_DELIVER").ok().as_deref() != Some("false")
}

#[derive(Debug)]
struct DeliveryFailure {
    message: String,
    permanent: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EmailPayload {
    pub to: String,
    pub subject: String,
    pub html: String,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct Notice {
    pub key: String,
    pub user_id: Option<String>,
    pub to: String,
    pub kind: String,
    pub title: String,
    pub message: String,
    pub link: Option<String>,
}

#[derive(Clone, Copy, Debug)]
pub enum BookingNoticeKind {
    Requested,
    Accepted,
    Confirmed,
    Declined,
    Expired,
    PaymentUpdated,
    PaymentInstructionsUpdated,
    PaymentReported,
    PaymentVerified,
    PaymentDisputed,
    PaymentReminder,
    Cancelled,
    RefundUpdated,
    Rescheduled,
    TransferUpdated,
    TransportationUpdated,
    NoShowUpdated,
    Completed,
    SafetyAlert,
    ItineraryChanged,
}

impl BookingNoticeKind {
    fn label(self) -> &'static str {
        match self {
            Self::Requested => "Booking request received",
            Self::Accepted => "Booking accepted — awaiting payment",
            Self::Confirmed => "Booking confirmed",
            Self::Declined => "Booking request declined",
            Self::Expired => "Booking request expired",
            Self::PaymentUpdated => "Booking payment status updated",
            Self::PaymentInstructionsUpdated => "Payment instructions available",
            Self::PaymentReported => "External payment reported",
            Self::PaymentVerified => "External payment verified",
            Self::PaymentDisputed => "External payment declined or disputed",
            Self::PaymentReminder => "Booking payment deadline reminder",
            Self::Cancelled => "Booking cancelled",
            Self::RefundUpdated => "Refund resolution updated",
            Self::Rescheduled => "Tour rescheduling update",
            Self::TransferUpdated => "Participant transfer update",
            Self::TransportationUpdated => "Transportation arrangement updated",
            Self::NoShowUpdated => "Booking attendance record updated",
            Self::Completed => "Tour completed — share your review",
            Self::SafetyAlert => "Tour safety or operational update",
            Self::ItineraryChanged => "Tour itinerary updated",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Requested => "requested",
            Self::Accepted => "accepted",
            Self::Confirmed => "confirmed",
            Self::Declined => "declined",
            Self::Expired => "expired",
            Self::PaymentUpdated => "payment",
            Self::PaymentInstructionsUpdated => "payment_instructions",
            Self::PaymentReported => "payment_reported",
            Self::PaymentVerified => "payment_verified",
            Self::PaymentDisputed => "payment_disputed",
            Self::PaymentReminder => "payment_reminder",
            Self::Cancelled => "cancelled",
            Self::RefundUpdated => "refund",
            Self::Rescheduled => "rescheduled",
            Self::TransferUpdated => "transfer",
            Self::TransportationUpdated => "transportation",
            Self::NoShowUpdated => "no_show",
            Self::Completed => "completed",
            Self::SafetyAlert => "safety_alert",
            Self::ItineraryChanged => "itinerary",
        }
    }
}

pub struct BookingRecipient<'a> {
    pub user_id: &'a str,
    pub email: &'a str,
    pub role: &'a str,
}

/// Call only after the booking write commits. A delivery failure never changes booking state.
pub async fn queue_booking_update(
    booking_id: &str,
    event_id: &str,
    kind: BookingNoticeKind,
    message: &str,
    tourist: BookingRecipient<'_>,
    guide: BookingRecipient<'_>,
) {
    for recipient in [tourist, guide] {
        let notice = Notice {
            key: format!("booking:{booking_id}:{event_id}:{}:{}", kind.key(), recipient.role),
            user_id: Some(recipient.user_id.to_owned()),
            to: recipient.email.to_owned(),
            kind: kind.key().into(),
            title: kind.label().into(),
            message: message.into(),
            link: Some(format!("/{}/bookings", recipient.role)),
        };
        if let Err(error) = queue_notice(notice).await {
            tracing::error!(%error, booking_id, role = recipient.role, "Could not queue booking notification");
        }
    }
}

pub struct ResendOutbox;

impl Transport for ResendOutbox {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        if !email.cc().is_empty() || !email.bcc().is_empty() || !email.attachments().is_empty() {
            return Err(laravel::abort(422));
        }
        let bucket = chrono::Utc::now().timestamp() / 15;
        for (index, address) in email.to().iter().enumerate() {
            let key = format!(
                "mail:account:{}:{}:{bucket}:{index}",
                address.email().trim().to_ascii_lowercase(),
                email.subject()
            );
            let payload = EmailPayload {
                to: address.email().to_owned(),
                subject: email.subject().to_owned(),
                html: branded_html(email.subject(), email.html().unwrap_or("")),
                text: email.text().unwrap_or("").to_owned(),
            };
            let owner = owner_for_email(address.email()).await?;
            enqueue(
                &Notice {
                    key,
                    user_id: owner,
                    to: address.email().to_owned(),
                    kind: "account".into(),
                    title: email.subject().to_owned(),
                    message: "Account email queued for delivery.".into(),
                    link: None,
                },
                payload,
            )
            .await?;
        }
        Ok(SentMessage::new(email.id()))
    }
}

pub async fn queue_notice(notice: Notice) -> laravel::Result<()> {
    if notice.to.trim().is_empty() || notice.key.len() > 200 {
        return Err(laravel::abort(422));
    }
    let email_link = notice
        .link
        .as_deref()
        .filter(|link| link.starts_with('/') && !link.starts_with("//"))
        .map(|link| {
            format!(
                "{}{}",
                std::env::var("FRONTEND_URL")
                    .unwrap_or_else(|_| "http://localhost:5173".into())
                    .trim_end_matches('/'),
                link
            )
        });
    let html = branded_html(
        &notice.title,
        &format!(
            "<p style=\"margin:16px 0;font-size:15px;line-height:1.6;color:#1e293b\">{}</p>{}",
            escape(&notice.message),
            email_link
                .as_deref()
                .map(|link| format!(
                    "<p style=\"margin:24px 0 8px\"><a href=\"{}\" style=\"display:inline-block;background:#1B5E20;color:#ffffff;text-decoration:none;font-weight:700;font-size:14px;padding:12px 20px;border-radius:10px\">Open in ImpaExplore</a></p>",
                    escape(link)
                ))
                .unwrap_or_default()
        ),
    );
    let payload = EmailPayload {
        to: notice.to.clone(),
        subject: notice.title.clone(),
        html,
        text: format!(
            "{}{}",
            notice.message,
            email_link
                .as_deref()
                .map(|link| format!("\n{link}"))
                .unwrap_or_default()
        ),
    };
    enqueue(&notice, payload).await
}

async fn enqueue(notice: &Notice, payload: EmailPayload) -> laravel::Result<()> {
    let encrypted = laravel::crypt::encrypt(&payload)?;
    let collection = mongo::database().await?.collection::<Document>("notifications");
    let result = collection
        .insert_one(doc! {
            "_id": &notice.key, "user_id": &notice.user_id, "to": &notice.to,
            "kind": &notice.kind, "title": &notice.title, "message": &notice.message,
            "link": &notice.link, "payload": encrypted, "status": "pending",
            "attempts": 0, "next_attempt_at": mongodb::bson::DateTime::now(),
            "created_at": mongodb::bson::DateTime::now(), "read_at": Bson::Null,
        })
        .await;
    match result {
        Ok(_) => {
            if auto_deliver_enabled()
                && let Ok((api_key, sender)) = sender_config()
            {
                let id = notice.key.clone();
                tokio::spawn(async move {
                    if let Err(error) = deliver_single(&api_key, &sender, &id, &payload).await {
                        tracing::warn!(%error, id = %id, "Immediate background Resend delivery deferred to notifications:work");
                    }
                });
            }
            Ok(())
        }
        Err(error) if error.to_string().contains("E11000") => Ok(()),
        Err(error) => Err(database_error(error)),
    }
}

async fn deliver_single(api_key: &str, sender: &str, id: &str, payload: &EmailPayload) -> laravel::Result<bool> {
    let db = mongo::database().await?;
    if claim_by_id_in(&db, id).await?.is_none() {
        return Ok(false);
    }
    let resend = Resend::new(api_key);
    let result = send_payload(&resend, sender, id, payload).await;
    finish(id, result).await?;
    Ok(true)
}

pub async fn run_worker_loop() {
    if sender_config().is_err() {
        return;
    }
    tracing::info!("ImpaExplore background notification worker started.");
    loop {
        match deliver_due(25).await {
            Ok(0) => tokio::time::sleep(std::time::Duration::from_secs(5)).await,
            Ok(_) => {}
            Err(error) => {
                tracing::warn!(%error, "Background notification worker error");
                tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            }
        }
    }
}

pub async fn deliver_due(limit: usize) -> laravel::Result<usize> {
    let (key, sender) = sender_config()?;
    let resend = Resend::new(&key);
    let mut count = 0;
    for _ in 0..limit.min(100) {
        let Some(record) = claim().await? else { break };
        let id = record.get_str("_id").map_err(|_| laravel::abort(500))?.to_owned();
        let encrypted = record.get_str("payload").map_err(|_| laravel::abort(500))?;
        let payload: EmailPayload = laravel::crypt::decrypt(encrypted)?;
        let result = send_payload(&resend, &sender, &id, &payload).await;
        finish(&id, result).await?;
        count += 1;
    }
    Ok(count)
}

async fn send_payload(
    resend: &Resend,
    sender: &str,
    id: &str,
    payload: &EmailPayload,
) -> Result<String, DeliveryFailure> {
    let options = CreateEmailBaseOptions::new(format!("ImpaExplore <{sender}>"), [&payload.to], &payload.subject)
        .with_html(&payload.html)
        .with_text(&payload.text)
        .with_idempotency_key(id);
    resend
        .emails
        .send(options)
        .await
        .map(|sent| sent.id.to_string())
        .map_err(|error| {
            let permanent = error
                .status()
                .is_some_and(|status| (400..500).contains(&status) && status != 408 && status != 429);
            DeliveryFailure {
                message: error.to_string(),
                permanent,
            }
        })
}

/// Validate the configured sender locally. A sending-only Resend key cannot read domains;
/// Resend itself enforces the verified domain and the key's domain restriction on send.
pub fn sender_config() -> laravel::Result<(String, String)> {
    let key = std::env::var("RESEND_API_KEY").map_err(|_| laravel::abort(503))?;
    let sender = std::env::var("MAIL_FROM_ADDRESS").map_err(|_| laravel::abort(503))?;
    let expected_domain = std::env::var("RESEND_SENDER_DOMAIN").map_err(|_| laravel::abort(503))?;
    if key.trim().is_empty() || !valid_sender(&sender, &expected_domain) {
        tracing::error!("Resend key, sender address, or verified sender domain is not configured");
        return Err(laravel::abort(503));
    }
    Ok((key, sender))
}

fn valid_sender(sender: &str, expected_domain: &str) -> bool {
    let Some((local, domain)) = sender.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !local.contains(char::is_whitespace)
        && !domain.is_empty()
        && domain == expected_domain
        && domain != "example.com"
        && domain != "resend.dev"
        && domain.contains('.')
        && domain.split('.').all(|label| {
            !label.is_empty()
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        })
}

async fn claim_by_id_in(db: &mongodb::Database, id: &str) -> laravel::Result<Option<Document>> {
    let now = mongodb::bson::DateTime::now();
    let lease = mongodb::bson::DateTime::from_millis(now.timestamp_millis() + 120_000);
    db.collection::<Document>("notifications")
        .find_one_and_update(
            doc! {
                "_id": id,
                "status": { "$in": ["pending", "retry"] },
                "next_attempt_at": { "$lte": now },
                "attempts": { "$lt": MAX_ATTEMPTS },
                "$or": [ { "lease_until": { "$exists": false } }, { "lease_until": { "$lte": now } } ],
            },
            doc! { "$set": { "status": "sending", "lease_until": lease }, "$inc": { "attempts": 1 } },
        )
        .return_document(ReturnDocument::After)
        .await
        .map_err(database_error)
}

async fn claim() -> laravel::Result<Option<Document>> {
    let now = mongodb::bson::DateTime::now();
    let lease = mongodb::bson::DateTime::from_millis(now.timestamp_millis() + 120_000);
    mongo::database()
        .await?
        .collection::<Document>("notifications")
        .find_one_and_update(
            doc! { "status": { "$in": ["pending", "retry", "sending"] },
            "next_attempt_at": { "$lte": now }, "attempts": { "$lt": MAX_ATTEMPTS },
            "$or": [ { "lease_until": { "$exists": false } }, { "lease_until": { "$lte": now } } ] },
            doc! { "$set": { "status": "sending", "lease_until": lease }, "$inc": { "attempts": 1 } },
        )
        .return_document(ReturnDocument::After)
        .await
        .map_err(database_error)
}

async fn finish(id: &str, result: Result<String, DeliveryFailure>) -> laravel::Result<()> {
    let collection = mongo::database().await?.collection::<Document>("notifications");
    let record = collection
        .find_one(doc! { "_id": id })
        .await
        .map_err(database_error)?
        .ok_or_else(|| laravel::abort(404))?;
    let attempts = record.get_i32("attempts").unwrap_or(1);
    let accepted_id = result.as_ref().ok().cloned();
    let change = match result {
        Ok(resend_id) => doc! { "$set": { "status": "sent", "resend_id": resend_id,
        "sent_at": mongodb::bson::DateTime::now() },
        "$unset": { "payload": "", "lease_until": "", "last_error": "" } },
        Err(error) => {
            let delay = (30_i64 * 2_i64.pow((attempts - 1).clamp(0, 5) as u32)).min(1800);
            let next =
                mongodb::bson::DateTime::from_millis(mongodb::bson::DateTime::now().timestamp_millis() + delay * 1000);
            doc! { "$set": { "status": if error.permanent || attempts >= MAX_ATTEMPTS { "failed" } else { "retry" },
            "next_attempt_at": next, "last_error": error.message.chars().take(300).collect::<String>() },
            "$unset": { "lease_until": "" } }
        }
    };
    collection
        .update_one(doc! { "_id": id, "status": "sending" }, change)
        .await
        .map_err(database_error)?;
    if let Some(accepted_id) = accepted_id {
        let db = mongo::database().await?;
        let mut events = db
            .collection::<Document>("notification_webhook_events")
            .find(doc! { "email_id": &accepted_id })
            .sort(doc! { "received_at": 1 })
            .await
            .map_err(database_error)?;
        while events.advance().await.map_err(database_error)? {
            let event = events.deserialize_current().map_err(database_error)?;
            if let Ok(event_type) = event.get_str("event_type") {
                update_delivery_status(&db, &accepted_id, event_type).await?;
            }
        }
    }
    Ok(())
}

pub async fn list_for_user(user_id: &str) -> laravel::Result<Vec<Document>> {
    let mut cursor = mongo::database()
        .await?
        .collection::<Document>("notifications")
        .find(doc! { "user_id": user_id })
        .sort(doc! { "created_at": -1 })
        .limit(50)
        .await
        .map_err(database_error)?;
    let mut items = Vec::new();
    while cursor.advance().await.map_err(database_error)? {
        let mut item = cursor.deserialize_current().map_err(database_error)?;
        for private in [
            "payload",
            "to",
            "last_error",
            "lease_until",
            "next_attempt_at",
            "attempts",
            "resend_id",
            "user_id",
        ] {
            item.remove(private);
        }
        items.push(item);
    }
    Ok(items)
}

pub async fn mark_read(user_id: &str, id: &str) -> laravel::Result<bool> {
    let changed = mongo::database()
        .await?
        .collection::<Document>("notifications")
        .update_one(
            doc! { "_id": id, "user_id": user_id },
            doc! { "$set": { "read_at": mongodb::bson::DateTime::now() } },
        )
        .await
        .map_err(database_error)?;
    Ok(changed.matched_count == 1)
}

pub async fn mark_unread(user_id: &str, id: &str) -> laravel::Result<bool> {
    let changed = mongo::database()
        .await?
        .collection::<Document>("notifications")
        .update_one(
            doc! { "_id": id, "user_id": user_id },
            doc! { "$set": { "read_at": Bson::Null } },
        )
        .await
        .map_err(database_error)?;
    Ok(changed.matched_count == 1)
}

pub async fn unread_count_for_user(user_id: &str) -> laravel::Result<u64> {
    mongo::database()
        .await?
        .collection::<Document>("notifications")
        .count_documents(doc! { "user_id": user_id, "read_at": Bson::Null })
        .await
        .map_err(database_error)
}

pub async fn mark_all_read(user_id: &str) -> laravel::Result<u64> {
    let changed = mongo::database()
        .await?
        .collection::<Document>("notifications")
        .update_many(
            doc! { "user_id": user_id, "read_at": Bson::Null },
            doc! { "$set": { "read_at": mongodb::bson::DateTime::now() } },
        )
        .await
        .map_err(database_error)?;
    Ok(changed.modified_count)
}

pub async fn apply_webhook(event_id: &str, email_id: &str, event_type: &str) -> laravel::Result<()> {
    let db = mongo::database().await?;
    apply_webhook_in(&db, event_id, email_id, event_type).await
}

async fn apply_webhook_in(
    db: &mongodb::Database,
    event_id: &str,
    email_id: &str,
    event_type: &str,
) -> laravel::Result<()> {
    let events = db.collection::<Document>("notification_webhook_events");
    match events
        .insert_one(doc! { "_id": event_id, "email_id": email_id,
        "event_type": event_type, "received_at": mongodb::bson::DateTime::now() })
        .await
    {
        Ok(_) => {}
        Err(error) if error.to_string().contains("E11000") => {}
        Err(error) => return Err(database_error(error)),
    }
    update_delivery_status(db, email_id, event_type).await
}

async fn update_delivery_status(db: &mongodb::Database, email_id: &str, event_type: &str) -> laravel::Result<()> {
    let status = match event_type {
        "email.delivered" => Some("delivered"),
        "email.bounced" => Some("bounced"),
        "email.failed" | "email.suppressed" | "email.complained" => Some("failed"),
        "email.delivery_delayed" => Some("delayed"),
        _ => None,
    };
    if let Some(status) = status {
        db.collection::<Document>("notifications")
            .update_one(
                doc! { "resend_id": email_id, "status": { "$nin": ["delivered", "bounced", "failed"] } },
                doc! { "$set": { "status": status,
                "delivery_updated_at": mongodb::bson::DateTime::now() } },
            )
            .await
            .map_err(database_error)?;
    }
    Ok(())
}

async fn owner_for_email(email: &str) -> laravel::Result<Option<String>> {
    let user = mongo::database()
        .await?
        .collection::<Document>("users")
        .find_one(doc! { "email": email.to_lowercase(), "status": "active" })
        .await
        .map_err(database_error)?;
    Ok(user.and_then(|user| user.get_str("id").ok().map(str::to_owned)))
}

pub fn branded_html(title: &str, content: &str) -> String {
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"></head><body style=\"margin:0;background:#FAFAF8;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,Arial,sans-serif;color:#0f172a\"><table role=\"presentation\" width=\"100%\" cellspacing=\"0\" cellpadding=\"0\"><tr><td align=\"center\" style=\"padding:24px 16px\"><table role=\"presentation\" width=\"100%\" style=\"max-width:600px;background:#ffffff;border:1px solid #e2e8f0;border-radius:16px;overflow:hidden\"><tr><td style=\"background:#1B5E20;color:#ffffff;padding:22px 28px;font-size:22px;font-weight:800\">Impa<span style=\"color:#fde047\">Explore</span></td></tr><tr><td style=\"padding:28px\"><h1 style=\"margin:0 0 12px;font-size:22px;line-height:1.3;color:#1B5E20\">{}</h1>{}</td></tr><tr><td style=\"padding:18px 28px;background:#f8fafc;border-top:1px solid #e2e8f0;color:#475569;font-size:12px;line-height:1.5\">ImpaExplore · Independent local guide marketplace in Impasug-ong, Bukidnon (not affiliated with LGU or DOT).</td></tr></table></td></tr></table></body></html>",
        escape(title),
        content
    )
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn database_error(error: mongodb::error::Error) -> laravel::Error {
    tracing::error!(%error, "MongoDB notification operation failed");
    laravel::abort(503)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    #[test]
    fn sender_requires_an_explicit_matching_domain() {
        assert!(valid_sender("hello@mail.iotpowered.online", "mail.iotpowered.online"));
        for (sender, domain) in [
            ("hello@example.com", "example.com"),
            ("hello@resend.dev", "resend.dev"),
            ("hello@mail.iotpowered.online", "other.example"),
            ("hello@@mail.iotpowered.online", "mail.iotpowered.online"),
            ("hello@localhost", "localhost"),
            ("hello@bad-.example", "bad-.example"),
            ("hello @mail.iotpowered.online", "mail.iotpowered.online"),
        ] {
            assert!(!valid_sender(sender, domain), "accepted invalid sender {sender}");
        }
    }

    fn mock_resend(status: &str, response: &'static str) -> (Resend, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let status = status.to_owned();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(5)))
                .unwrap();
            let mut buffer = [0_u8; 16_384];
            let length = stream.read(&mut buffer).unwrap();
            let request = String::from_utf8_lossy(&buffer[..length]).to_string();
            let reply = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response}",
                response.len()
            );
            stream.write_all(reply.as_bytes()).unwrap();
            request
        });
        let config = resend_rs::ConfigBuilder::new("re_test")
            .base_url(format!("http://{address}").parse().unwrap())
            .build();
        (Resend::with_config(config), handle)
    }

    #[tokio::test]
    async fn sends_with_sdk_and_reuses_the_outbox_idempotency_key() {
        let (resend, request) = mock_resend("200 OK", r#"{"id":"email_mock_1"}"#);
        let payload = EmailPayload {
            to: "tourist@example.invalid".into(),
            subject: "Booking update".into(),
            html: branded_html("Booking update", "<p>Confirmed</p>"),
            text: "Confirmed".into(),
        };
        let id = send_payload(&resend, "updates@impa.example", "booking:123:tourist", &payload)
            .await
            .unwrap();
        assert_eq!(id, "email_mock_1");
        let request = request.join().unwrap().to_lowercase();
        assert!(request.contains("idempotency-key: booking:123:tourist"));
        assert!(request.contains("booking update"));
    }

    #[tokio::test]
    async fn records_mocked_resend_rejection_as_failure() {
        let (resend, request) = mock_resend(
            "422 Unprocessable Entity",
            r#"{"name":"validation_error","message":"Invalid sender","statusCode":422}"#,
        );
        let payload = EmailPayload {
            to: "tourist@example.invalid".into(),
            subject: "Update".into(),
            html: "<p>Update</p>".into(),
            text: "Update".into(),
        };
        let failure = send_payload(&resend, "updates@impa.example", "booking:123:tourist", &payload)
            .await
            .unwrap_err();
        assert!(failure.permanent);
        request.join().unwrap();
    }

    #[tokio::test]
    async fn keeps_rate_limited_resend_responses_retryable() {
        let (resend, request) = mock_resend(
            "429 Too Many Requests",
            r#"{"name":"rate_limit_exceeded","message":"Try again","statusCode":429}"#,
        );
        let payload = EmailPayload {
            to: "tourist@example.invalid".into(),
            subject: "Update".into(),
            html: "<p>Update</p>".into(),
            text: "Update".into(),
        };
        let failure = send_payload(&resend, "updates@impa.example", "booking:123:tourist", &payload)
            .await
            .unwrap_err();
        assert!(!failure.permanent);
        request.join().unwrap();
    }

    #[tokio::test]
    #[ignore = "requires MONGODB_TEST_URI"]
    async fn webhook_events_update_delivery_without_duplicate_history() {
        let uri = std::env::var("MONGODB_TEST_URI").expect("set MONGODB_TEST_URI to an isolated local MongoDB");
        let client = mongodb::Client::with_uri_str(uri).await.unwrap();
        let name = format!(
            "impa_notification_test_{}",
            mongodb::bson::oid::ObjectId::new().to_hex()
        );
        let db = client.database(&name);
        let collection = db.collection::<Document>("notifications");
        collection
            .insert_one(doc! { "_id": "notice_1", "resend_id": "email_mock_1", "status": "sent" })
            .await
            .unwrap();
        apply_webhook_in(&db, "msg_1", "email_mock_1", "email.delivered")
            .await
            .unwrap();
        apply_webhook_in(&db, "msg_1", "email_mock_1", "email.delivered")
            .await
            .unwrap();
        apply_webhook_in(&db, "msg_2", "email_mock_1", "email.delivery_delayed")
            .await
            .unwrap();
        let notice = collection.find_one(doc! { "_id": "notice_1" }).await.unwrap().unwrap();
        assert_eq!(notice.get_str("status").unwrap(), "delivered");
        let count = db
            .collection::<Document>("notification_webhook_events")
            .count_documents(doc! {})
            .await
            .unwrap();
        assert_eq!(count, 2);
        db.drop().await.unwrap();
    }

    #[tokio::test]
    #[ignore = "requires MONGODB_TEST_URI"]
    async fn atomic_single_claim_prevents_duplicate_send_with_concurrent_worker() {
        let uri = std::env::var("MONGODB_TEST_URI").expect("set MONGODB_TEST_URI to an isolated local MongoDB");
        let client = mongodb::Client::with_uri_str(uri).await.unwrap();
        let name = format!("impa_claim_test_{}", mongodb::bson::oid::ObjectId::new().to_hex());
        let db = client.database(&name);
        db.collection::<Document>("notifications")
            .insert_one(doc! {
                "_id": "mail:account:test@example.invalid:Verify:1:0",
                "status": "pending",
                "attempts": 0_i32,
                "next_attempt_at": mongodb::bson::DateTime::now(),
            })
            .await
            .unwrap();
        let (first, second) = tokio::join!(
            claim_by_id_in(&db, "mail:account:test@example.invalid:Verify:1:0"),
            claim_by_id_in(&db, "mail:account:test@example.invalid:Verify:1:0")
        );
        let claimed_count = usize::from(first.unwrap().is_some()) + usize::from(second.unwrap().is_some());
        assert_eq!(
            claimed_count, 1,
            "only one concurrent caller may claim the notification"
        );
        db.drop().await.unwrap();
    }
}
