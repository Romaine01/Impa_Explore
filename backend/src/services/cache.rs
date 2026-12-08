use std::time::Duration;

use laravel::cache::Store;
use mongodb::bson::{Document, doc};

use crate::services::mongo;

pub struct MongoCache;

impl Store for MongoCache {
    async fn get(&self, key: &str) -> laravel::Result<Option<String>> {
        let collection = mongo::database().await?.collection::<Document>("cache");
        let found = collection
            .find_one(doc! { "_id": key, "expires_at": { "$gt": now() } })
            .await
            .map_err(database_error)?;
        Ok(found.and_then(|entry| entry.get_str("value").ok().map(str::to_owned)))
    }

    async fn put(&self, key: &str, value: String, ttl: Duration) -> laravel::Result<()> {
        mongo::database()
            .await?
            .collection::<Document>("cache")
            .update_one(
                doc! { "_id": key },
                doc! { "$set": { "value": value, "expires_at": expiry(ttl) } },
            )
            .upsert(true)
            .await
            .map_err(database_error)?;
        Ok(())
    }

    async fn add(&self, key: &str, value: String, ttl: Duration) -> laravel::Result<bool> {
        let collection = mongo::database().await?.collection::<Document>("cache");
        let updated = collection
            .update_one(
                doc! { "_id": key, "expires_at": { "$lte": now() } },
                doc! { "$set": { "value": &value, "expires_at": expiry(ttl) } },
            )
            .await
            .map_err(database_error)?;
        if updated.matched_count == 1 {
            return Ok(true);
        }
        match collection
            .insert_one(doc! { "_id": key, "value": value, "expires_at": expiry(ttl) })
            .await
        {
            Ok(_) => Ok(true),
            Err(error) if error.to_string().contains("E11000") => Ok(false),
            Err(error) => Err(database_error(error)),
        }
    }

    async fn increment(&self, key: &str, by: i64) -> laravel::Result<Option<i64>> {
        let collection = mongo::database().await?.collection::<Document>("cache");
        for _ in 0..10 {
            let Some(entry) = collection
                .find_one(doc! { "_id": key, "expires_at": { "$gt": now() } })
                .await
                .map_err(database_error)?
            else {
                return Ok(None);
            };
            let old = entry.get_str("value").map_err(|_| laravel::abort(500))?;
            let previous = old.parse::<i64>().map_err(|_| laravel::abort(500))?;
            let next = previous.checked_add(by).ok_or_else(|| laravel::abort(500))?;
            let changed = collection
                .update_one(
                    doc! { "_id": key, "value": old, "expires_at": { "$gt": now() } },
                    doc! { "$set": { "value": next.to_string() } },
                )
                .await
                .map_err(database_error)?;
            if changed.matched_count == 1 {
                return Ok(Some(next));
            }
        }
        Err(laravel::abort(503))
    }

    async fn forget(&self, key: &str) -> laravel::Result<bool> {
        let removed = mongo::database()
            .await?
            .collection::<Document>("cache")
            .delete_one(doc! { "_id": key, "expires_at": { "$gt": now() } })
            .await
            .map_err(database_error)?;
        Ok(removed.deleted_count == 1)
    }

    async fn flush(&self) -> laravel::Result<()> {
        mongo::database()
            .await?
            .collection::<Document>("cache")
            .delete_many(doc! {})
            .await
            .map_err(database_error)?;
        Ok(())
    }

    async fn compare_and_swap(
        &self,
        key: &str,
        current: Option<&str>,
        new: String,
        ttl: Duration,
    ) -> laravel::Result<bool> {
        let Some(current) = current else {
            return self.add(key, new, ttl).await;
        };
        let changed = mongo::database()
            .await?
            .collection::<Document>("cache")
            .update_one(
                doc! { "_id": key, "value": current, "expires_at": { "$gt": now() } },
                doc! { "$set": { "value": new, "expires_at": expiry(ttl) } },
            )
            .await
            .map_err(database_error)?;
        Ok(changed.matched_count == 1)
    }
}

fn now() -> mongodb::bson::DateTime {
    mongodb::bson::DateTime::now()
}

fn expiry(ttl: Duration) -> mongodb::bson::DateTime {
    mongodb::bson::DateTime::from_millis(now().timestamp_millis().saturating_add(ttl.as_millis() as i64))
}

fn database_error(error: mongodb::error::Error) -> laravel::Error {
    tracing::error!(%error, "MongoDB cache operation failed");
    laravel::abort(503)
}
