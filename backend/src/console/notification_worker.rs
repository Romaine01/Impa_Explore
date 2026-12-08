use laravel::console::{Console, command};

use crate::services::notifications;

/// Send due MongoDB notification records with Resend; run continuously under a process manager.
#[command("notifications:work")]
async fn work(console: &mut Console) -> laravel::Result<()> {
    notifications::sender_config()?;
    console.info("ImpaExplore notification worker started.");
    loop {
        let sent = notifications::deliver_due(25).await?;
        if sent == 0 {
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        }
    }
}
