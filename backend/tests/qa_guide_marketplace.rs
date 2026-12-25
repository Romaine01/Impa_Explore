use app::{
    http::handlers::public_catalog::BrowseQuery,
    services::{guide_marketplace, mongo},
};
use laravel::testing::prelude::*;
use mongodb::bson::{Document, doc};

fn query() -> BrowseQuery {
    BrowseQuery {
        search: None,
        destination: None,
        specialty: None,
        service: None,
        activity: None,
        tour_type: None,
        transportation: None,
        min_price: None,
        max_price: None,
        min_rating: None,
        departure_date: None,
        sort: None,
        page: 1,
    }
}

#[tokio::test]
async fn populated_public_guides_only_include_approved_published_profiles_and_real_prices() {
    let uri = std::env::var("MONGODB_URI").expect("run through scripts/qa-test-local.sh");
    assert!(
        uri.starts_with("mongodb://127.0.0.1:"),
        "QA tests require loopback MongoDB"
    );
    assert!(
        uri.contains("replicaSet=impaexplore-rs"),
        "QA tests require the isolated replica set"
    );
    let stamp = mongodb::bson::oid::ObjectId::new().to_hex();
    let name = format!("impa_qa_marketplace_{stamp}");
    unsafe {
        std::env::set_var("MONGODB_DATABASE", &name);
    }
    let app = app::testing::create();
    app.scope(|| async {
        let db = mongo::database().await.expect("isolated QA database");
        let profiles = db.collection::<Document>("guide_profiles");
        profiles.insert_many([
            doc! {"slug": "qa-published", "user_id": "qa-guide", "name": "QA Trail Guide", "specialties": ["hiking"], "published": true, "approved": true, "status": "active"},
            doc! {"slug": "qa-pending", "user_id": "qa-pending", "name": "QA Pending Guide", "published": true, "approved": false, "status": "active"},
            doc! {"slug": "qa-hidden", "user_id": "qa-hidden", "name": "QA Hidden Guide", "published": false, "approved": true, "status": "active"},
        ]).await.unwrap();
        db.collection::<Document>("destinations").insert_one(doc! {"slug": "qa-trail", "published": true}).await.unwrap();
        db.collection::<Document>("tours").insert_one(doc! {"slug": "qa-tour", "destination_slug": "qa-trail", "published": true}).await.unwrap();
        db.collection::<Document>("itineraries").insert_one(doc! {"slug": "qa-itinerary", "guide_id": "qa-guide", "experience_slug": "qa-tour", "tour_type": "exclusive", "published": true, "version": 1}).await.unwrap();
        db.collection::<Document>("tour_offers").insert_one(doc! {"_id": "qa-offer", "guide_id": "qa-guide", "experience_slug": "qa-tour", "itinerary_slug": "qa-itinerary", "exclusive_price_cents": 50_000, "active": true}).await.unwrap();

        let result = guide_marketplace::browse(&query()).await.unwrap();
        assert_eq!(result["total"], 1);
        assert_eq!(result["data"][0]["slug"], "qa-published");
        assert_eq!(result["data"][0]["starting_price_cents"], 50_000);
        assert_eq!(result["data"][0]["published_tour_count"], 1);

        let mut filtered = query();
        filtered.search = Some("pending".into());
        assert_eq!(guide_marketplace::browse(&filtered).await.unwrap()["total"], 0);
        filtered.search = Some("trail".into());
        filtered.min_price = Some(500);
        filtered.max_price = Some(500);
        assert_eq!(guide_marketplace::browse(&filtered).await.unwrap()["total"], 1);
        filtered.min_price = Some(501);
        filtered.max_price = Some(600);
        assert_eq!(guide_marketplace::browse(&filtered).await.unwrap()["total"], 0);
        filtered.max_price = Some(100);
        assert!(guide_marketplace::browse(&filtered).await.is_err());

        db.drop().await.unwrap();
    }).await;
}
