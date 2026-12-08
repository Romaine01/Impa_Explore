use mongodb::bson::{Document, doc};
use serde::{Deserialize, Serialize};

use crate::services::mongo;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GuideApplication {
    pub id: String,
    pub user_id: String,
    pub phone: String,
    pub experience: String,
    pub specialties: Vec<String>,
    pub portfolio_url: Option<String>,
    pub document_name: String,
    pub status: String,
    pub created_at: String,
}

pub async fn create(application: GuideApplication) -> laravel::Result<()> {
    mongo::database()
        .await?
        .collection::<Document>("guide_applications")
        .create_index(
            mongodb::IndexModel::builder()
                .keys(doc! { "user_id": 1, "status": 1 })
                .build(),
        )
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    mongo::database()
        .await?
        .collection::<Document>("guide_applications")
        .insert_one(mongodb::bson::to_document(&application).map_err(|error| laravel::Error::msg(error.to_string()))?)
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    Ok(())
}

pub async fn for_user(user_id: &str) -> laravel::Result<Vec<GuideApplication>> {
    let mut cursor = mongo::database()
        .await?
        .collection::<Document>("guide_applications")
        .find(doc! { "user_id": user_id })
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    let mut applications = Vec::new();
    while cursor
        .advance()
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?
    {
        let doc = cursor
            .deserialize_current()
            .map_err(|error| laravel::Error::msg(error.to_string()))?;
        applications.push(mongodb::bson::from_document(doc).map_err(|error| laravel::Error::msg(error.to_string()))?);
    }
    Ok(applications)
}

pub async fn pending() -> laravel::Result<Vec<GuideApplication>> {
    let mut cursor = mongo::database()
        .await?
        .collection::<Document>("guide_applications")
        .find(doc! { "status": "pending" })
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    let mut applications = Vec::new();
    while cursor
        .advance()
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?
    {
        let doc = cursor
            .deserialize_current()
            .map_err(|error| laravel::Error::msg(error.to_string()))?;
        applications.push(mongodb::bson::from_document(doc).map_err(|error| laravel::Error::msg(error.to_string()))?);
    }
    Ok(applications)
}

pub async fn decide(id: &str, status: &str) -> laravel::Result<Option<GuideApplication>> {
    let collection = mongo::database().await?.collection::<Document>("guide_applications");
    let updated = collection
        .find_one_and_update(
            doc! { "id": id, "status": "pending" },
            doc! { "$set": { "status": status } },
        )
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    updated
        .map(|doc| mongodb::bson::from_document(doc).map_err(|error| laravel::Error::msg(error.to_string())))
        .transpose()
}
