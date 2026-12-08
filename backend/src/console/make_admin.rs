use laravel::console::{Console, command};

use crate::services::accounts::MongoUsers;

/// Promote an existing verified account to administrator.
#[command("accounts:make-admin")]
async fn make_admin(email: String, console: &mut Console) -> laravel::Result<()> {
    if MongoUsers::promote_verified_admin(&email).await? {
        console.success("Verified account promoted to administrator.");
    } else {
        console.error("No active verified account matches that address.");
    }
    Ok(())
}
