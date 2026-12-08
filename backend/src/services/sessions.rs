use std::time::Duration;

use laravel::session::{Identity, SessionStore, Write};
use mongodb::bson::{Document, doc};

use crate::services::mongo;

pub struct MongoSessions;

impl SessionStore for MongoSessions {
    async fn read(&self, id: &str, lifetime: Duration) -> laravel::Result<Option<String>> {
        let cutoff = mongodb::bson::DateTime::from_millis(
            mongodb::bson::DateTime::now().timestamp_millis() - lifetime.as_millis() as i64,
        );
        let record = mongo::database()
            .await?
            .collection::<Document>("sessions")
            .find_one(doc! { "_id": id, "updated_at": { "$gt": cutoff } })
            .await
            .map_err(database_error)?;
        Ok(record.and_then(|document| document.get_str("payload").ok().map(str::to_owned)))
    }

    async fn write(
        &self,
        id: &str,
        payload: String,
        _lifetime: Duration,
        identity: &Identity,
        write: Write,
    ) -> laravel::Result<()> {
        let collection = mongo::database().await?.collection::<Document>("sessions");
        let fields = doc! {
            "payload": payload,
            "updated_at": mongodb::bson::DateTime::now(),
            "user_id": identity.user_id().map(ToString::to_string),
            "ip_address": identity.ip_address().map(|ip| ip.to_string()),
            "user_agent": identity.user_agent(),
        };
        match write {
            Write::New => {
                collection
                    .update_one(doc! { "_id": id }, doc! { "$set": fields })
                    .upsert(true)
                    .await
                    .map_err(database_error)?;
            }
            Write::Existing => {
                collection
                    .update_one(doc! { "_id": id }, doc! { "$set": fields })
                    .await
                    .map_err(database_error)?;
            }
        }
        Ok(())
    }

    async fn destroy(&self, id: &str) -> laravel::Result<()> {
        mongo::database()
            .await?
            .collection::<Document>("sessions")
            .delete_one(doc! { "_id": id })
            .await
            .map_err(database_error)?;
        Ok(())
    }

    async fn collect_garbage(&self, lifetime: Duration) -> laravel::Result<()> {
        let cutoff = mongodb::bson::DateTime::from_millis(
            mongodb::bson::DateTime::now().timestamp_millis() - lifetime.as_millis() as i64,
        );
        mongo::database()
            .await?
            .collection::<Document>("sessions")
            .delete_many(doc! { "updated_at": { "$lte": cutoff } })
            .await
            .map_err(database_error)?;
        Ok(())
    }
}

fn database_error(error: mongodb::error::Error) -> laravel::Error {
    tracing::error!(%error, "MongoDB session operation failed");
    laravel::abort(503)
}
