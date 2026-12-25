use app::{http::handlers::accounts, services::mongo};
use mongodb::bson::{Bson, Document, doc};
use sha1::{Digest, Sha1};
use std::time::Duration;

/// Generates a local signed link for a synthetic QA account when outbound mail is disabled.
/// Run explicitly with `QA_VERIFY_EMAIL` and `QA_LINK_FILE`; never in ordinary suites.
#[tokio::test]
#[ignore = "manual isolated QA helper"]
async fn write_local_qa_verification_link() {
    let uri = std::env::var("MONGODB_URI").expect("explicit QA URI");
    assert!(uri.starts_with("mongodb://127.0.0.1:27028/"));
    assert_eq!(std::env::var("MONGODB_DATABASE").unwrap(), "impaexplore_qa");
    let email = std::env::var("QA_VERIFY_EMAIL").expect("QA_VERIFY_EMAIL");
    assert!(email.ends_with("@example.test") || email == "yanreyestrada@gmail.com");
    let file = std::env::var("QA_LINK_FILE").expect("QA_LINK_FILE");
    assert!(file.starts_with("/private/tmp/impaexplore-qa-"));
    let app = app::testing::configure()
        .with_envs([
            ("APP_URL", "http://127.0.0.1:8001"),
            ("FRONTEND_URL", "http://127.0.0.1:5184"),
        ])
        .create();
    app.scope(|| async {
        let db = mongo::database().await.unwrap();
        let hello = db.run_command(doc! { "hello": 1 }).await.unwrap();
        assert_eq!(hello.get_str("setName").unwrap(), "impaexplore-rs");
        assert_eq!(hello.get_str("me").unwrap(), "127.0.0.1:27028");
        assert!(hello.get_bool("isWritablePrimary").unwrap());
        let user = db
            .collection::<Document>("users")
            .find_one(doc! { "email": &email })
            .await
            .unwrap()
            .expect("QA account exists");
        assert_eq!(user.get_str("status").unwrap(), "active");
        assert!(matches!(user.get("email_verified_at"), Some(Bson::Null)));
        let id = user.get_str("id").unwrap();
        let hash: String = Sha1::digest(email.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let url = app
            .scope(async || {
                laravel::url::temporary_signed_route(
                    accounts::verify_email,
                    Duration::from_secs(600),
                    [("id", id), ("hash", hash.as_str())],
                )
            })
            .await
            .unwrap();
        std::fs::write(file, url).unwrap();
    })
    .await;
}
