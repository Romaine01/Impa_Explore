use app::services::accounts::MongoUsers;
use app::{http::handlers::accounts, services::mongo};
use laravel::auth::UserProvider;
use laravel::testing::MakesHttpRequests;
use mongodb::bson::{Bson, Document, doc};
use sha1::{Digest, Sha1};
use std::time::Duration;

#[tokio::test]
async fn signed_link_verifies_without_a_login_session() {
    let database = format!("impa_verify_test_{}", mongodb::bson::oid::ObjectId::new().to_hex());
    unsafe { std::env::set_var("MONGODB_DATABASE", &database) };
    if std::env::var("MONGODB_URI").is_err() {
        unsafe { std::env::set_var("MONGODB_URI", "mongodb://127.0.0.1:27027/?replicaSet=impaexplore-rs") };
    }
    let app = app::testing::configure()
        .with_envs([
            ("APP_URL", "http://localhost"),
            ("FRONTEND_URL", "http://localhost:5173"),
        ])
        .create();
    app.scope(|| async {
        let db = mongo::database().await.expect("MongoDB for isolated test");
        let id = mongodb::bson::oid::ObjectId::new().to_hex();
        let email = "signed-verification@example.test";
        db.collection::<Document>("users")
            .insert_one(doc! {
                "id": &id, "name": "Signed Link Test", "email": email, "role": "tourist", "status": "active",
                "password": "unused", "email_verified_at": Bson::Null, "remember_token": Bson::Null,
            })
            .await
            .unwrap();

        let hash: String = Sha1::digest(email.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let url = app
            .scope(async || {
                laravel::url::temporary_signed_route(
                    accounts::verify_email,
                    Duration::from_secs(60),
                    [("id", id.as_str()), ("hash", hash.as_str())],
                )
            })
            .await
            .unwrap();
        let path = url.strip_prefix("http://localhost").unwrap();

        let changed = path.replacen("signature=", "signature=bad", 1);
        app.get(changed).await.assert_forbidden();
        let before = db
            .collection::<Document>("users")
            .find_one(doc! { "id": &id })
            .await
            .unwrap()
            .unwrap();
        assert!(matches!(before.get("email_verified_at"), Some(Bson::Null)));

        app.get(path)
            .await
            .assert_redirect_to("http://localhost:5173/login?verified=1");
        let after = db
            .collection::<Document>("users")
            .find_one(doc! { "id": &id })
            .await
            .unwrap()
            .unwrap();
        assert!(matches!(after.get("email_verified_at"), Some(Bson::String(_))));
        assert!(MongoUsers.find(&id).await.unwrap().unwrap().email_verified);
        db.drop().await.unwrap();
    })
    .await;
}
