use crate::services::media;
use laravel::console::{Console, command};

/// Retry storage deletions for photos no longer referenced by a record.
#[command("photos:cleanup")]
async fn work(console: &mut Console) -> laravel::Result<()> {
    console.info("ImpaExplore photo cleanup worker started.");
    loop {
        let processed = media::retry_queued_deletions(50).await?;
        if processed == 0 {
            tokio::time::sleep(std::time::Duration::from_secs(30)).await;
        }
    }
}
