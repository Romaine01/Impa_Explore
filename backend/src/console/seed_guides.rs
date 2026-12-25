use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

use laravel::console::{Console, command};
use mongodb::bson::{Document, doc};

use crate::services::{accounts::MongoUsers, form_rules, mongo};

const NAMES: [&str; 3] = ["Yanrey Estrada", "Sheila Mae Labadia", "Fernan Ray"];

/// Create the three requested guide accounts and private guide-profile drafts.
#[command("guides:seed-accounts")]
async fn seed_guides(
    yanrey_email: String,
    sheila_email: String,
    fernan_email: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let emails = [yanrey_email, sheila_email, fernan_email].map(|value| normalize_email(&value));
    if emails.iter().any(Option::is_none) {
        return Err(laravel::Error::msg("Enter three valid guide email addresses."));
    }
    let emails = emails.map(Option::unwrap);
    if emails[0] == emails[1] || emails[0] == emails[2] || emails[1] == emails[2] {
        return Err(laravel::Error::msg("Each guide needs a distinct email address."));
    }
    let db = mongo::database().await?;
    let users = db.collection::<Document>("users");
    let profiles = db.collection::<Document>("guide_profiles");

    // Check all existing accounts before changing any record.
    let mut existing = Vec::with_capacity(3);
    for (name, email) in NAMES.iter().zip(&emails) {
        if !form_rules::valid_name(name) {
            return Err(laravel::Error::msg("Invalid guide name."));
        }
        let record = users.find_one(doc! { "email": email }).await.map_err(database_error)?;
        if let Some(ref account) = record {
            if account.get_str("role").ok() != Some("guide") || account.get_str("name").ok() != Some(name) {
                return Err(laravel::Error::msg(format!(
                    "An existing account conflicts with {name}; no account was changed."
                )));
            }
        }
        existing.push(record);
    }

    let mut credentials: Option<(PathBuf, File)> = None;
    if existing.iter().any(Option::is_none) {
        credentials = Some(create_credential_file()?);
    }

    for ((name, email), record) in NAMES.iter().zip(&emails).zip(existing) {
        let user_id = if let Some(account) = record {
            account
                .get_str("id")
                .map_err(|_| laravel::Error::msg("Existing guide account is missing its ID."))?
                .to_owned()
        } else {
            let password = random_password()?;
            let account = MongoUsers::create_tourist(name, email, &password).await?;
            if !MongoUsers::promote_guide(&account.id).await? {
                return Err(laravel::Error::msg("Could not set the new account's guide role."));
            }
            if let Some((_, file)) = credentials.as_mut() {
                writeln!(file, "{name}\t{email}\t{password}").map_err(file_error)?;
                file.sync_all().map_err(file_error)?;
            }
            account.id
        };
        profiles
            .update_one(
                doc! { "user_id": &user_id },
                doc! { "$setOnInsert": {
                    "user_id": &user_id,
                    "slug": format!("guide-{user_id}"),
                    "name": name,
                    "biography": "",
                    "specialties": "",
                    "destinations": "",
                    "status": "active",
                    "approved": false,
                    "published": false,
                    "created_at": laravel::now().to_string(),
                } },
            )
            .upsert(true)
            .await
            .map_err(database_error)?;
        console.success(format!("Guide account and draft profile ready: {name}"));
    }
    if let Some((path, _)) = credentials {
        console.info(format!(
            "New one-time passwords were saved to {}. Keep the file private and delete it after delivery.",
            path.display()
        ));
    } else {
        console.info("All three guide accounts already existed; no passwords were changed.");
    }
    console.info(
        "Guide emails remain unverified, and draft profiles are not published until reviewed in the Admin Portal.",
    );
    Ok(())
}

fn normalize_email(value: &str) -> Option<String> {
    let value = value.trim().to_ascii_lowercase();
    if value.len() > 254 || value.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    let (local, domain) = value.split_once('@')?;
    if local.is_empty()
        || local.len() > 64
        || local.contains('@')
        || local.starts_with('.')
        || local.ends_with('.')
        || local.contains("..")
        || domain.contains('@')
        || domain.starts_with('.')
        || domain.ends_with('.')
        || domain.contains("..")
        || !domain.contains('.')
        || !domain
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
    {
        return None;
    }
    Some(value)
}

fn random_password() -> laravel::Result<String> {
    let mut bytes = [0_u8; 24];
    getrandom::fill(&mut bytes).map_err(|_| laravel::Error::msg("Could not generate a secure password."))?;
    Ok(format!(
        "Gd9!{}",
        bytes.iter().map(|byte| format!("{byte:02x}")).collect::<String>()
    ))
}

fn create_credential_file() -> laravel::Result<(PathBuf, File)> {
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("storage/app");
    fs::create_dir_all(&directory).map_err(file_error)?;
    let mut suffix = [0_u8; 8];
    getrandom::fill(&mut suffix).map_err(|_| laravel::Error::msg("Could not create a credential file."))?;
    let path = directory.join(format!(
        "guide-credentials-{}.txt",
        suffix.iter().map(|byte| format!("{byte:02x}")).collect::<String>()
    ));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let file = options.open(&path).map_err(file_error)?;
    Ok((path, file))
}

fn database_error(error: mongodb::error::Error) -> laravel::Error {
    tracing::error!(%error, "Guide account seed failed");
    laravel::abort(503)
}
fn file_error(error: std::io::Error) -> laravel::Error {
    tracing::error!(%error, "Guide credential file failed");
    laravel::Error::msg("Could not write private guide credentials.")
}

#[cfg(test)]
mod tests {
    use super::normalize_email;

    #[test]
    fn validates_seed_emails_without_changing_local_part() {
        assert_eq!(
            normalize_email(" Colladtesta@GMAIL.com ").as_deref(),
            Some("colladtesta@gmail.com")
        );
        assert!(normalize_email("bad@@gmail.com").is_none());
        assert!(normalize_email("not-an-email").is_none());
    }
}
