use std::io::Cursor;
use std::time::Duration;

use laravel::http::UploadedFile;
use laravel::storage;
use laravel::validation::invalid;
use mongodb::bson::{DateTime, Document, doc};

pub const MAX_PHOTO_BYTES: u64 = 5 * 1024 * 1024;
const MAX_IMAGE_DIMENSION: u32 = 16_384;
const MAX_IMAGE_ALLOCATION: u64 = 128 * 1024 * 1024;
const CLEANUP_RETRY_DELAY: Duration = Duration::from_secs(5 * 60);

fn use_s3() -> bool {
    std::env::var("AWS_BUCKET")
        .ok()
        .is_some_and(|bucket| !bucket.trim().is_empty())
        && std::env::var("APP_ENV").ok().as_deref() != Some("testing")
}

pub async fn store_photo(
    photo: UploadedFile,
    scope: &str,
    owner_id: &str,
    item_id: &str,
) -> laravel::Result<(String, String)> {
    if ![scope, owner_id, item_id].iter().all(|segment| safe_segment(segment)) {
        return Err(laravel::abort(422));
    }
    validate_photo(&photo).await?;

    let dir = format!("uploads/{scope}/{owner_id}/{item_id}");
    if use_s3() {
        let path = photo.store(&dir).disk("s3").await?;
        let disk = match storage::disk("s3") {
            Ok(disk) => disk,
            Err(error) => {
                let key = format!("s3:{path}");
                let cleanup_pending = delete_unreferenced_photo(&key).await;
                if cleanup_pending {
                    tracing::error!(storage_key = %key, "Could not clean up photo after storage configuration failed");
                }
                return Err(error);
            }
        };
        let url = match disk.url(&path).await {
            Ok(url) => url,
            Err(error) => {
                let key = format!("s3:{path}");
                let cleanup_pending = delete_unreferenced_photo(&key).await;
                if cleanup_pending {
                    tracing::error!(storage_key = %key, "Could not clean up photo after URL generation failed");
                }
                return Err(error);
            }
        };
        Ok((format!("s3:{path}"), url))
    } else {
        let path = photo.store(&dir).disk("local").await?;
        let clean = path.trim_start_matches('/');
        let url = format!("/api/v1/media/{clean}");
        Ok((format!("local:{clean}"), url))
    }
}

pub async fn validate_photo(photo: &UploadedFile) -> laravel::Result<()> {
    if !within_size_limit(photo.size()) {
        invalid!(photo => "Each image must be 5 MB or smaller.");
    }

    let bytes = photo.bytes().await.map_err(|error| {
        tracing::error!(%error, "Could not read uploaded image for validation");
        laravel::abort(503)
    })?;
    if !within_size_limit(bytes.len() as u64) {
        invalid!(photo => "Each image must be 5 MB or smaller.");
    }
    if !valid_image_content(&bytes) {
        invalid!(photo => "Upload a valid JPEG, PNG, or WebP image.");
    }

    Ok(())
}

fn within_size_limit(size: u64) -> bool {
    size <= MAX_PHOTO_BYTES
}

fn valid_image_content(bytes: &[u8]) -> bool {
    let Ok(format) = image::guess_format(bytes) else {
        return false;
    };
    if !matches!(
        format,
        image::ImageFormat::Jpeg | image::ImageFormat::Png | image::ImageFormat::WebP
    ) {
        return false;
    }

    let mut reader = image::ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_DIMENSION);
    limits.max_image_height = Some(MAX_IMAGE_DIMENSION);
    limits.max_alloc = Some(MAX_IMAGE_ALLOCATION);
    reader.limits(limits);
    reader.decode().is_ok()
}

pub async fn delete_photo(stored_key: &str) -> laravel::Result<()> {
    let (disk, path) = if let Some(path) = stored_key.strip_prefix("s3:") {
        ("s3", path)
    } else if let Some(path) = stored_key.strip_prefix("local:") {
        ("local", path)
    } else if !stored_key.is_empty() {
        ("s3", stored_key)
    } else {
        return Ok(());
    };
    if !safe_storage_path(path) {
        tracing::error!("Refusing to delete photo with an unsafe storage path");
        return Err(laravel::abort(422));
    }
    if disk == "s3" {
        storage::disk("s3")?.delete(path).await?;
    } else {
        storage::disk("local")?.delete(path).await?;
    }
    Ok(())
}

pub async fn delete_unreferenced_photo(stored_key: &str) -> bool {
    match delete_photo(stored_key).await {
        Ok(()) => false,
        Err(delete_error) => {
            let queued = async {
                let db = crate::services::mongo::database().await?;
                let now = DateTime::now();
                db.collection::<Document>("photo_cleanup_queue")
                    .update_one(
                        doc! { "_id": stored_key },
                        doc! {
                            "$setOnInsert": {
                                "key": stored_key,
                                "attempts": 0,
                                "created_at": now,
                                "next_attempt_at": DateTime::from_millis(now.timestamp_millis() + CLEANUP_RETRY_DELAY.as_millis() as i64),
                            }
                        },
                    )
                    .upsert(true)
                    .await?;
                Ok::<(), laravel::Error>(())
            }
            .await;

            if let Err(queue_error) = queued {
                tracing::error!(%delete_error, %queue_error, storage_key = %stored_key, "Photo deletion failed and cleanup could not be queued");
            } else {
                tracing::warn!(%delete_error, storage_key = %stored_key, "Photo cleanup queued for retry");
            }
            true
        }
    }
}

pub async fn retry_queued_deletions(batch_size: i64) -> laravel::Result<usize> {
    let db = crate::services::mongo::database().await?;
    let queue = db.collection::<Document>("photo_cleanup_queue");
    let now = DateTime::now();
    let mut cursor = queue
        .find(doc! { "next_attempt_at": { "$lte": now } })
        .sort(doc! { "created_at": 1 })
        .limit(batch_size)
        .await
        .map_err(database_error)?;
    let mut processed = 0;

    while cursor.advance().await.map_err(database_error)? {
        let entry: Document = cursor.deserialize_current().map_err(database_error)?;
        let Some(key) = entry.get_str("key").ok().map(str::to_owned) else {
            tracing::error!("Discarding photo cleanup record without a storage key");
            if let Some(id) = entry.get("_id") {
                queue.delete_one(doc! { "_id": id }).await.map_err(database_error)?;
            }
            continue;
        };
        let Some(id) = entry.get("_id") else {
            tracing::error!(storage_key = %key, "Discarding photo cleanup record without an identifier");
            continue;
        };

        match delete_photo(&key).await {
            Ok(()) => {
                queue.delete_one(doc! { "_id": id }).await.map_err(database_error)?;
            }
            Err(error) => {
                let attempts = entry.get_i32("attempts").unwrap_or(0) + 1;
                queue
                    .update_one(
                        doc! { "_id": id },
                        doc! {
                            "$set": {
                                "attempts": attempts,
                                "last_error": error.to_string(),
                                "next_attempt_at": DateTime::from_millis(DateTime::now().timestamp_millis() + CLEANUP_RETRY_DELAY.as_millis() as i64),
                            }
                        },
                    )
                    .await
                    .map_err(database_error)?;
                tracing::warn!(%error, storage_key = %key, attempts, "Queued photo cleanup retry failed");
            }
        }
        processed += 1;
    }

    Ok(processed)
}

fn database_error(error: mongodb::error::Error) -> laravel::Error {
    tracing::error!(%error, "Photo cleanup queue operation failed");
    laravel::abort(503)
}

fn safe_storage_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && path.split('/').all(|segment| segment != "." && safe_segment(segment))
}

pub fn safe_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment.len() <= 128
        && !segment.contains("..")
        && segment
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

pub fn content_type_for(filename: &str) -> Option<&'static str> {
    let lower = filename.to_ascii_lowercase();
    if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        Some("image/jpeg")
    } else if lower.ends_with(".png") {
        Some("image/png")
    } else if lower.ends_with(".webp") {
        Some("image/webp")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::{MAX_PHOTO_BYTES, safe_storage_path, valid_image_content, within_size_limit};

    fn encoded_image(format: image::ImageFormat) -> Vec<u8> {
        let image = image::DynamicImage::ImageRgb8(image::RgbImage::new(1, 1));
        let mut output = Cursor::new(Vec::new());
        image.write_to(&mut output, format).unwrap();
        output.into_inner()
    }

    #[test]
    fn accepts_decodable_jpeg_png_and_webp_images() {
        for format in [
            image::ImageFormat::Jpeg,
            image::ImageFormat::Png,
            image::ImageFormat::WebP,
        ] {
            assert!(valid_image_content(&encoded_image(format)));
        }
    }

    #[test]
    fn rejects_corrupted_and_unsupported_image_data() {
        let mut truncated = encoded_image(image::ImageFormat::Png);
        truncated.truncate(12);
        assert!(!valid_image_content(&truncated));
        assert!(!valid_image_content(b"GIF89a"));
        assert!(!valid_image_content(b"not an image"));
    }

    #[test]
    fn photo_limit_is_exactly_five_mib() {
        assert_eq!(MAX_PHOTO_BYTES, 5_242_880);
        assert!(within_size_limit(MAX_PHOTO_BYTES));
        assert!(!within_size_limit(MAX_PHOTO_BYTES + 1));
    }

    #[test]
    fn storage_cleanup_rejects_unsafe_paths() {
        assert!(safe_storage_path("uploads/profiles/user-id/image.webp"));
        assert!(!safe_storage_path("../private/document.pdf"));
        assert!(!safe_storage_path("/uploads/photo.jpg"));
        assert!(!safe_storage_path("uploads\\photo.jpg"));
        assert!(!safe_storage_path("uploads//photo.jpg"));
    }
}
