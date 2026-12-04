use mongodb::bson::{Document, doc};
use mongodb::options::IndexOptions;
use mongodb::{Client, IndexModel};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let uri = std::env::var("MONGODB_URI")?;
    if std::env::var("MONGODB_INIT_REPLICA_SET").as_deref() == Ok("1") {
        let direct = Client::with_uri_str("mongodb://127.0.0.1:27027/?directConnection=true").await?;
        direct
            .database("admin")
            .run_command(doc! { "replSetInitiate": {
                "_id": "impaexplore-rs",
                "members": [{ "_id": 0, "host": "127.0.0.1:27027" }]
            } })
            .await?;
    }
    let client = Client::with_uri_str(uri).await?;
    client.database("admin").run_command(doc! { "ping": 1 }).await?;

    let database_name = format!(
        "impaexplore_spike_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs()
    );
    let database = client.database(&database_name);
    let departures = database.collection::<Document>("departures");
    let events = database.collection::<Document>("events");

    let result = async {
        departures
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "code": 1 })
                    .options(IndexOptions::builder().unique(true).build())
                    .build(),
            )
            .await?;

        departures
            .insert_one(doc! { "code": "last-seat", "capacity": 1, "reserved": 0 })
            .await?;
        assert!(
            departures
                .insert_one(doc! { "code": "last-seat", "capacity": 1, "reserved": 0 })
                .await
                .is_err()
        );

        let initial = departures.find_one(doc! { "code": "last-seat" }).await?;
        assert_eq!(initial.unwrap().get_i32("reserved")?, 0);
        departures
            .update_one(doc! { "code": "last-seat" }, doc! { "$set": { "note": "updated" } })
            .await?;

        let reserve = || async {
            departures
                .update_one(
                    doc! { "code": "last-seat", "reserved": { "$lt": 1 } },
                    doc! { "$inc": { "reserved": 1 } },
                )
                .await
        };
        let (first, second) = tokio::join!(reserve(), reserve());
        assert_eq!(first?.matched_count + second?.matched_count, 1);

        let mut session = client.start_session().await?;
        session.start_transaction().await?;
        events
            .insert_one(doc! { "kind": "reservation", "code": "last-seat" })
            .session(&mut session)
            .await?;
        departures
            .update_one(
                doc! { "code": "last-seat" },
                doc! { "$set": { "transaction_checked": true } },
            )
            .session(&mut session)
            .await?;
        session.commit_transaction().await?;

        assert!(events.find_one(doc! { "kind": "reservation" }).await?.is_some());
        assert_eq!(
            departures
                .find_one(doc! { "code": "last-seat" })
                .await?
                .unwrap()
                .get_i32("reserved")?,
            1
        );
        departures.delete_one(doc! { "code": "last-seat" }).await?;
        assert!(departures.find_one(doc! { "code": "last-seat" }).await?.is_none());
        Ok::<(), Box<dyn std::error::Error>>(())
    }
    .await;

    database.drop().await?;
    result?;
    println!("MongoDB integration spike passed: ping, CRUD, unique index, transaction, concurrent last seat");
    Ok(())
}
