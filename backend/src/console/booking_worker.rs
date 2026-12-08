use crate::services::bookings;
use laravel::console::{Console, command};

/// Expire pending requests and unpaid reservations; run under a process manager.
#[command("bookings:work")]
async fn work(console: &mut Console) -> laravel::Result<()> {
    console.info("ImpaExplore booking expiration worker started.");
    loop {
        let count = bookings::expire_due(100).await?;
        if count == 0 {
            tokio::time::sleep(std::time::Duration::from_secs(10)).await;
        }
    }
}
