use laravel::auth::{Authenticated, MustVerifyEmail};
use laravel::http::Json;
use mongodb::bson::{Document, doc};
use serde_json::{Value, json};

use crate::services::{
    accounts::{Account, Role},
    mongo,
};

pub async fn summary(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    if account.role != Role::Admin || !account.has_verified_email() {
        return Err(laravel::abort(403));
    }

    let db = mongo::database().await?;
    let registered_tourists = db
        .collection::<Document>("users")
        .count_documents(doc! { "role": "tourist", "status": "active" })
        .await
        .map_err(db_error)?;
    let registered_guides = db
        .collection::<Document>("users")
        .count_documents(doc! { "role": "guide", "status": "active" })
        .await
        .map_err(db_error)?;
    let approved_guides = db
        .collection::<Document>("guide_profiles")
        .count_documents(doc! { "approved": true, "status": "active" })
        .await
        .map_err(db_error)?;
    let pending_guide_applications = db
        .collection::<Document>("guide_applications")
        .count_documents(doc! { "status": "pending" })
        .await
        .map_err(db_error)?;
    let published_destinations = db
        .collection::<Document>("destinations")
        .count_documents(doc! {
            "published": true,
            "archived": { "$ne": true },
            "closed": { "$ne": true }
        })
        .await
        .map_err(db_error)?;
    let pending_destination_submissions = db
        .collection::<Document>("destinations")
        .count_documents(doc! {
            "submitted_by_guide_id": { "$exists": true, "$ne": "" },
            "published": false,
            "verification_status": "pending_review",
            "archived": { "$ne": true }
        })
        .await
        .map_err(db_error)?;
    let reports_requiring_attention = db
        .collection::<Document>("booking_reports")
        .count_documents(doc! { "status": { "$in": ["open", "under_review"] } })
        .await
        .map_err(db_error)?;

    let mut activity_cursor = db
        .collection::<Document>("audit_logs")
        .find(doc! {
            "$or": [
                {
                    "$and": [
                        { "action": { "$in": ["publish", "unpublish", "archive", "close", "reopen", "update_cover", "approve_guide", "unpublish_guide"] } },
                        { "resource": { "$regex": "^(destinations|guide_profiles)/" } }
                    ]
                },
                { "action": { "$regex": "^report_moderated_" } }
            ]
        })
        .sort(doc! { "created_at": -1 })
        .limit(6)
        .await
        .map_err(db_error)?;
    let mut recent_activity = Vec::new();
    while activity_cursor.advance().await.map_err(db_error)? {
        let item = activity_cursor.deserialize_current().map_err(db_error)?;
        let action = item.get_str("action").unwrap_or_default();
        let resource = item.get_str("resource").unwrap_or_default();
        let kind = if resource.starts_with("destinations/") {
            "destination"
        } else if resource.starts_with("guide_profiles/") {
            "guide"
        } else {
            "report"
        };
        let created_at = item.get_str("created_at").unwrap_or_default();
        recent_activity.push(json!({
            "action": action,
            "kind": kind,
            "created_at": created_at
        }));
    }

    Ok(Json(json!({
        "data": {
            "registered_tourists": registered_tourists,
            "registered_guides": registered_guides,
            "approved_guides": approved_guides,
            "pending_guide_applications": pending_guide_applications,
            "published_destinations": published_destinations,
            "pending_destination_submissions": pending_destination_submissions,
            "reports_requiring_attention": reports_requiring_attention,
            "recent_activity": recent_activity
        }
    })))
}

fn db_error(error: mongodb::error::Error) -> laravel::Error {
    tracing::error!(%error, "Admin dashboard summary failed");
    laravel::abort(503)
}
