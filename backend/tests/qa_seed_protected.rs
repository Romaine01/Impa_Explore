use app::services::{
    bookings::{self, DepartureDraft, OfferDraft},
    mongo,
};
use chrono::{Duration, FixedOffset, Utc};
use mongodb::bson::{Document, doc};

/// Explicitly run once against the disposable QA node to create browser fixtures.
#[tokio::test]
#[ignore = "manual isolated QA fixture creation"]
async fn seed_published_guide_tour_and_joiners_departure() {
    let uri = std::env::var("MONGODB_URI").expect("explicit QA URI");
    assert!(uri.starts_with("mongodb://127.0.0.1:27028/"));
    assert_eq!(std::env::var("MONGODB_DATABASE").unwrap(), "impaexplore_qa");
    let app = app::testing::create();
    app.scope(|| async {
        let db = mongo::database().await.unwrap();
        let hello = db.run_command(doc! { "hello": 1 }).await.unwrap();
        assert_eq!(hello.get_str("setName").unwrap(), "impaexplore-rs");
        assert_eq!(hello.get_str("me").unwrap(), "127.0.0.1:27028");
        assert!(hello.get_bool("isWritablePrimary").unwrap());
        assert!(db.collection::<Document>("tours").find_one(doc! { "slug": "qa71b-tour" }).await.unwrap().is_none());

        db.collection::<Document>("destinations")
            .insert_one(doc! { "slug": "qa71b-destination", "title": "QA Trail Destination", "summary": "Synthetic QA destination", "description": "Synthetic QA destination for isolated booking tests.", "location": "Impasug-ong", "published": true, "archived": false, "closed": false })
            .await.unwrap();
        db.collection::<Document>("tours")
            .insert_one(doc! { "slug": "qa71b-tour", "title": "QA Guided Trail", "summary": "Synthetic QA tour", "description": "Synthetic QA tour for isolated booking tests.", "destination_slug": "qa71b-destination", "published": true, "archived": false, "closed": false })
            .await.unwrap();
        db.collection::<Document>("itineraries")
            .insert_one(doc! { "slug": "qa71b-itinerary", "guide_id": "qa71b-approved-guide", "experience_slug": "qa71b-tour", "title": "QA Trail Morning", "tour_type": "both", "published": true, "version": 1, "activities": [{ "day": 1, "time": "08:00", "title": "QA Walk", "details": "Synthetic guided walk" }] })
            .await.unwrap();
        let offer = bookings::save_offer("qa71b-approved-guide", OfferDraft {
            experience_slug: "qa71b-tour".into(),
            itinerary_slug: "qa71b-itinerary".into(),
            exclusive_price: "500.00".into(),
            maximum_participants: 2,
            reservation_fee: "0".into(),
            cancellation_policy: "QA cancellation allowed until one day before departure.".into(),
            cancellation_cutoff_hours: 24,
            inclusions: String::new(),
            exclusions: String::new(),
        }).await.unwrap();
        let offset = FixedOffset::east_opt(8 * 3600).unwrap();
        let day = (Utc::now().with_timezone(&offset) + Duration::days(4))
            .format("%Y-%m-%d").to_string();
        let cutoff = Utc::now().with_timezone(&offset) + Duration::days(2);
        bookings::create_departure("qa71b-approved-guide", DepartureDraft {
            offer_id: offer["id"].as_str().unwrap().into(),
            date: day,
            time: "08:00".into(),
            cutoff_date: cutoff.format("%Y-%m-%d").to_string(),
            cutoff_time: cutoff.format("%H:%M").to_string(),
            minimum_participants: 1,
            maximum_participants: 1,
            price_per_person: "300.00".into(),
            open: true,
        }).await.unwrap();
    }).await;
}
