use mongodb::Client;
use mongodb::bson::doc;
use serde::{Deserialize, Serialize};
use tokio::sync::OnceCell;

static CLIENT: OnceCell<Client> = OnceCell::const_new();

#[derive(Debug, Serialize, Deserialize)]
pub struct DestinationSummary {
    pub slug: String,
    pub title: String,
    pub summary: String,
    #[serde(default)]
    pub locale: String,
}

pub async fn published_destinations() -> Result<Vec<DestinationSummary>, Box<dyn std::error::Error + Send + Sync>> {
    let client = CLIENT
        .get_or_try_init(|| async {
            let uri = std::env::var("MONGODB_URI")?;
            Client::with_uri_str(uri)
                .await
                .map_err(|error| Box::new(error) as Box<dyn std::error::Error + Send + Sync>)
        })
        .await?;

    let collection = client
        .database("impaexplore")
        .collection::<DestinationSummary>("destinations");
    let mut cursor = collection
        .find(doc! { "published": true, "closed": { "$ne": true }, "archived": { "$ne": true } })
        .sort(doc! { "title": 1, "slug": 1 })
        .limit(20)
        .await?;
    let mut destinations = Vec::new();
    while cursor.advance().await? {
        destinations.push(cursor.deserialize_current()?);
    }
    Ok(destinations)
}
