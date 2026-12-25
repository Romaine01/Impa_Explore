use laravel::console::{Console, command};

use crate::services::{destination_research, mongo, public_catalog};

/// Seed verified Impasug-ong destinations and safely migrate legacy tour records into `tours`.
#[command("destinations:seed-impasugong")]
async fn seed(console: &mut Console) -> laravel::Result<()> {
    let db = mongo::database().await?;
    let count = destination_research::seed_impasugong_destinations(&db).await?;
    public_catalog::ensure_tours_migrated(&db).await?;
    console.info(&format!(
        "Verified Impasug-ong destination catalog synced ({count} records checked; legacy tours migrated)."
    ));
    Ok(())
}
