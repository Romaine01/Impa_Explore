use laravel::auth::{Authenticatable, MustVerifyEmail, UserProvider};
use laravel::container::singleton;
use laravel::hash::PasswordHash;
use mongodb::bson::{Document, doc};
use mongodb::{IndexModel, options::IndexOptions};
use serde::{Deserialize, Serialize};

use crate::services::mongo;

#[derive(Clone, Debug, Serialize, MustVerifyEmail)]
pub struct Account {
    pub id: String,
    pub name: String,
    pub email: String,
    pub role: Role,
    #[auth(email_verified_at)]
    pub email_verified: bool,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Tourist,
    Guide,
    Admin,
}

#[derive(Deserialize)]
struct AccountRecord {
    id: String,
    name: String,
    email: String,
    role: Role,
    email_verified_at: Option<String>,
    password: String,
    remember_token: Option<String>,
}

impl From<AccountRecord> for Account {
    fn from(record: AccountRecord) -> Self {
        Self {
            id: record.id,
            name: record.name,
            email: record.email,
            role: record.role,
            email_verified: record.email_verified_at.is_some(),
            password: record.password.into(),
            remember_token: record.remember_token,
        }
    }
}

impl Authenticatable for Account {
    type Id = String;

    fn auth_id(&self) -> String {
        self.id.clone()
    }
    fn auth_password(&self) -> Option<&PasswordHash> {
        Some(&self.password)
    }
    fn remember_token(&self) -> Option<&str> {
        self.remember_token.as_deref()
    }
}

impl From<&Account> for laravel::mail::Address {
    fn from(account: &Account) -> Self {
        laravel::mail::Address::new(&account.email).with_name(&account.name)
    }
}

pub struct MongoUsers;

#[singleton]
async fn mongo_users() -> laravel::Result<MongoUsers> {
    Ok(MongoUsers)
}

impl MongoUsers {
    pub async fn promote_verified_admin(email: &str) -> laravel::Result<bool> {
        let normalized = email.trim().to_lowercase();
        let result = mongo::database().await?.collection::<Document>("users")
            .update_one(
                doc! { "email": normalized, "status": "active", "email_verified_at": { "$ne": mongodb::bson::Bson::Null } },
                doc! { "$set": { "role": "admin" } },
            ).await.map_err(database_error)?;
        Ok(result.matched_count == 1)
    }

    pub async fn create_tourist(name: &str, email: &str, password: &str) -> laravel::Result<Account> {
        let collection = mongo::database().await?.collection::<Document>("users");
        collection
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "email": 1 })
                    .options(IndexOptions::builder().unique(true).build())
                    .build(),
            )
            .await
            .map_err(database_error)?;
        let id = mongodb::bson::oid::ObjectId::new().to_hex();
        let hash = laravel::hash::make(password).await?;
        let normalized_email = email.trim().to_lowercase();
        let account = Account {
            id: id.clone(),
            name: name.trim().to_owned(),
            email: normalized_email.clone(),
            role: Role::Tourist,
            email_verified: false,
            password: hash.clone(),
            remember_token: None,
        };
        collection
            .insert_one(doc! {
                "id": id, "name": &account.name, "email": normalized_email,
                "role": "tourist", "status": "active", "password": hash.as_str(),
                "email_verified_at": mongodb::bson::Bson::Null,
                "remember_token": mongodb::bson::Bson::Null,
            })
            .await
            .map_err(|error| {
                if error.to_string().contains("E11000") {
                    laravel::abort(422)
                } else {
                    database_error(error)
                }
            })?;
        Ok(account)
    }

    pub async fn update_profile(user_id: &str, name: &str, email: &str) -> laravel::Result<()> {
        let normalized_email = email.trim().to_lowercase();
        let result = mongo::database()
            .await?
            .collection::<Document>("users")
            .update_one(
                doc! { "id": user_id },
                doc! { "$set": {
                    "name": name.trim(), "email": &normalized_email, "email_verified_at": mongodb::bson::Bson::Null,
                }},
            )
            .await
            .map_err(|error| {
                if error.to_string().contains("E11000") {
                    laravel::abort(422)
                } else {
                    database_error(error)
                }
            })?;
        if result.matched_count == 0 {
            return Err(laravel::abort(404));
        }
        Ok(())
    }

    pub async fn update_password(user_id: &str, password: &str) -> laravel::Result<()> {
        let hash = laravel::hash::make(password).await?;
        Self.update(user_id, doc! { "$set": { "password": hash.as_str() } })
            .await
    }

    pub async fn promote_guide(user_id: &str) -> laravel::Result<bool> {
        let result = mongo::database()
            .await?
            .collection::<Document>("users")
            .update_one(
                doc! { "id": user_id, "status": "active" },
                doc! { "$set": { "role": "guide" } },
            )
            .await
            .map_err(database_error)?;
        Ok(result.matched_count == 1)
    }

    async fn lookup(filter: Document) -> laravel::Result<Option<Account>> {
        let record = mongo::database()
            .await?
            .collection::<AccountRecord>("users")
            .find_one(filter)
            .await
            .map_err(database_error)?;
        Ok(record.map(Account::from))
    }
}

impl UserProvider for MongoUsers {
    type User = Account;

    async fn find(&self, id: &String) -> laravel::Result<Option<Account>> {
        Self::lookup(doc! { "id": id, "status": "active" }).await
    }

    async fn find_for_login(&self, email: &str) -> laravel::Result<Option<Account>> {
        Self::lookup(doc! { "email": email, "status": "active" }).await
    }

    async fn update_password(&self, user: &Account, password: &PasswordHash) -> laravel::Result<()> {
        self.update(&user.id, doc! { "$set": { "password": password.as_str() } })
            .await
    }

    async fn update_remember_token(&self, user: &Account, token: &str) -> laravel::Result<()> {
        self.update(&user.id, doc! { "$set": { "remember_token": token } })
            .await
    }

    async fn mark_email_as_verified(&self, user: &Account) -> laravel::Result<()> {
        self.update(
            &user.id,
            doc! { "$set": { "email_verified_at": mongodb::bson::DateTime::now().to_string() } },
        )
        .await
    }
}

impl MongoUsers {
    async fn update(&self, id: &str, change: Document) -> laravel::Result<()> {
        mongo::database()
            .await?
            .collection::<Document>("users")
            .update_one(doc! { "id": id }, change)
            .await
            .map_err(database_error)?;
        Ok(())
    }
}

fn database_error(error: mongodb::error::Error) -> laravel::Error {
    tracing::error!(%error, "MongoDB account operation failed");
    laravel::abort(503)
}
