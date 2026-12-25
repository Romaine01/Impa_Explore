use app::services::{
    accounts::{Account, Role},
    destination_research,
    guide_destinations::{self, GuideDestinationDraft},
    mongo, public_catalog,
    tourist_experiences::{self, TouristExperienceDraft},
};
use laravel::testing::prelude::*;
use mongodb::bson::{Document, doc};

fn test_account(id: &str, name: &str, email: &str, role: Role) -> Account {
    Account {
        id: id.into(),
        name: name.into(),
        email: email.into(),
        role,
        email_verified: true,
        password: String::new().into(),
        remember_token: None,
    }
}

#[tokio::test]
async fn tourist_experiences_guide_destinations_tours_and_role_isolation() {
    let stamp = mongodb::bson::oid::ObjectId::new().to_hex();
    let db_name = format!("impa_exp_dest_test_{stamp}");
    unsafe {
        std::env::set_var("MONGODB_DATABASE", &db_name);
    }
    let app = app::testing::create();

    // 1. HTTP Role & Guest Guards
    app.get("/api/v1/tourist/experiences")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/v1/admin/dashboard-summary")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/v1/guide/destinations")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();

    // Public /api/v1/marketplace/experiences is removed (404), while /api/v1/marketplace/tours succeeds (200)
    app.get("/api/v1/marketplace/experiences")
        .header("Accept", "application/json")
        .await
        .assert_not_found();
    app.get("/api/v1/marketplace/tours")
        .header("Accept", "application/json")
        .await
        .assert_ok();

    let admin = test_account("admin-role-test", "Admin User", "admin-exp@example.test", Role::Admin);
    let guide = test_account("guide-role-test", "Guide User", "guide-exp@example.test", Role::Guide);
    let tourist = test_account(
        "tourist-role-test",
        "Tourist User",
        "tourist-exp@example.test",
        Role::Tourist,
    );

    app.scope(|| async {
        let db = mongo::database().await.expect("test database");
        db.collection::<Document>("users")
            .insert_many([
                doc! { "id": &admin.id, "name": &admin.name, "email": &admin.email, "role": "admin", "status": "active", "password": "unused", "email_verified_at": "2026-12-09T00:00:00Z" },
                doc! { "id": &guide.id, "name": &guide.name, "email": &guide.email, "role": "guide", "status": "active", "password": "unused", "email_verified_at": "2026-12-09T00:00:00Z" },
                doc! { "id": &tourist.id, "name": &tourist.name, "email": &tourist.email, "role": "tourist", "status": "active", "password": "unused", "email_verified_at": "2026-12-09T00:00:00Z" },
            ])
            .await
            .unwrap();
        db.collection::<Document>("guide_profiles")
            .insert_one(doc! {
                "slug": "verified-guide",
                "user_id": &guide.id,
                "status": "active",
                "approved": true,
                "published": false
            })
            .await
            .unwrap();
        db.collection::<Document>("audit_logs")
            .insert_one(doc! {
                "actor_id": &admin.id,
                "action": "approve_guide",
                "resource": "guide_profiles/verified-guide",
                "created_at": "2026-12-08T10:30:00+08:00"
            })
            .await
            .unwrap();
    })
    .await;

    // Admin CANNOT access /api/v1/admin/marketplace/experiences OR /api/v1/tourist/experiences
    app.get("/api/v1/admin/marketplace/experiences")
        .acting_as(&admin)
        .header("Accept", "application/json")
        .await
        .assert_forbidden();
    app.get("/api/v1/tourist/experiences")
        .acting_as(&admin)
        .header("Accept", "application/json")
        .await
        .assert_forbidden();
    app.delete("/api/v1/tourist/experiences/somepostid123")
        .acting_as(&admin)
        .header("Accept", "application/json")
        .await
        .assert_forbidden();
    app.get("/api/v1/profile-photo")
        .acting_as(&admin)
        .header("Accept", "application/json")
        .await
        .assert_forbidden();

    // Admin CAN still access /api/v1/admin/marketplace/destinations
    app.get("/api/v1/admin/marketplace/destinations")
        .acting_as(&admin)
        .header("Accept", "application/json")
        .await
        .assert_ok();
    app.get("/api/v1/admin/dashboard-summary")
        .acting_as(&admin)
        .header("Accept", "application/json")
        .await
        .assert_ok()
        .assert_json(json!({
            "data": {
                "registered_tourists": 1,
                "registered_guides": 1,
                "approved_guides": 1,
                "pending_guide_applications": 0,
                "published_destinations": 0,
                "pending_destination_submissions": 0,
                "reports_requiring_attention": 0,
                "recent_activity": [{
                    "action": "approve_guide",
                    "kind": "guide",
                    "created_at": "2026-12-08T10:30:00+08:00"
                }]
            }
        }));

    // Guide CANNOT access /api/v1/tourist/experiences, CAN access /api/v1/guide/destinations
    app.get("/api/v1/tourist/experiences")
        .acting_as(&guide)
        .header("Accept", "application/json")
        .await
        .assert_forbidden();
    app.get("/api/v1/admin/dashboard-summary")
        .acting_as(&guide)
        .header("Accept", "application/json")
        .await
        .assert_forbidden();
    app.get("/api/v1/guide/destinations")
        .acting_as(&guide)
        .header("Accept", "application/json")
        .await
        .assert_ok();
    app.get("/api/v1/guide/gallery")
        .acting_as(&guide)
        .header("Accept", "application/json")
        .await
        .assert_ok();

    // Tourist CANNOT access /api/v1/guide/destinations, CAN access /api/v1/tourist/experiences
    app.get("/api/v1/guide/destinations")
        .acting_as(&tourist)
        .header("Accept", "application/json")
        .await
        .assert_forbidden();
    app.get("/api/v1/tourist/experiences")
        .acting_as(&tourist)
        .header("Accept", "application/json")
        .await
        .assert_ok();
    app.get("/api/v1/profile-photo")
        .acting_as(&tourist)
        .header("Accept", "application/json")
        .await
        .assert_ok()
        .assert_json(json!({ "url": null }));
    app.get("/api/v1/guide/gallery")
        .acting_as(&tourist)
        .header("Accept", "application/json")
        .await
        .assert_forbidden();
    app.get("/api/v1/admin/dashboard-summary")
        .acting_as(&tourist)
        .header("Accept", "application/json")
        .await
        .assert_forbidden();

    app.scope(|| async {
        let db = mongo::database().await.expect("test database");

        // 2. Seed verified Impasug-ong destinations
        let seeded = destination_research::seed_impasugong_destinations(&db)
            .await
            .expect("seed destinations");
        assert!(seeded >= 10);

        let ranch = db
            .collection::<Document>("destinations")
            .find_one(doc! { "slug": "communal-ranch" })
            .await
            .unwrap()
            .expect("communal-ranch");
        assert!(ranch.get_bool("published").unwrap());
        assert!(!ranch.get_str("last_verified_date").unwrap_or("").is_empty());
        assert!(
            ranch
                .get_array("source_references")
                .map(|arr| !arr.is_empty())
                .unwrap_or(false)
        );

        let pinaanan = db
            .collection::<Document>("destinations")
            .find_one(doc! { "slug": "pinaanan-bridge" })
            .await
            .unwrap()
            .expect("pinaanan-bridge");
        assert!(!pinaanan.get_bool("published").unwrap());

        let atv = db
            .collection::<Document>("destinations")
            .find_one(doc! { "slug": "impasugong-atv-adventure" })
            .await
            .unwrap()
            .expect("impasugong-atv-adventure");
        assert!(!atv.get_bool("published").unwrap());

        // 3. Safe migration from legacy `experiences` bookable tours into `tours`
        db.collection::<Document>("experiences")
            .insert_one(doc! {
                "slug": "legacy-ranch-ride",
                "title": "Legacy Ranch Horseback Tour",
                "summary": "Guided horseback circuit.",
                "description": "Guided horseback circuit across Capitan Bayong pastures.",
                "destination_slug": "communal-ranch",
                "published": true,
                "archived": false
            })
            .await
            .unwrap();

        public_catalog::ensure_tours_migrated(&db).await.expect("migrate tours");
        let migrated_tour = public_catalog::detail("tours", "legacy-ranch-ride")
            .await
            .unwrap()
            .expect("migrated tour visible in /tours");
        assert_eq!(migrated_tour.get_str("title").unwrap(), "Legacy Ranch Horseback Tour");

        // 4. Tourist Experiences CRUD + Ownership enforcement
        let post = tourist_experiences::create(
            "tourist-a",
            "Ana Santos",
            TouristExperienceDraft {
                destination_slug: "communal-ranch".into(),
                title: "Morning fog over Capitan Bayong".into(),
                description:
                    "Arrived at 6:00 AM after registering at the tourism center; clear views across the pastureland."
                        .into(),
                travel_date: "2026-11-20".into(),
            },
        )
        .await
        .expect("create tourist post");
        let post_id = post["id"].as_str().unwrap().to_owned();

        assert!(
            tourist_experiences::create(
                "tourist-a",
                "Ana Santos",
                TouristExperienceDraft {
                    destination_slug: "pinaanan-bridge".into(),
                    title: "Unpublished destination attempt".into(),
                    description: "Should fail because destination is not yet published.".into(),
                    travel_date: "2026-11-20".into(),
                },
            )
            .await
            .is_err()
        );

        let viewed_by_b = tourist_experiences::get_for_tourist("tourist-b", &post_id)
            .await
            .unwrap()
            .expect("post visible to other tourists");
        assert_eq!(viewed_by_b["is_owner"], false);

        assert!(
            tourist_experiences::update(
                "tourist-b",
                &post_id,
                TouristExperienceDraft {
                    destination_slug: "communal-ranch".into(),
                    title: "Hijacked title".into(),
                    description: "Attempting unauthorized edit by another tourist.".into(),
                    travel_date: "2026-11-20".into(),
                },
            )
            .await
            .is_err()
        );
        assert!(tourist_experiences::delete("tourist-b", &post_id).await.is_err());

        let updated = tourist_experiences::update(
            "tourist-a",
            &post_id,
            TouristExperienceDraft {
                destination_slug: "cedar".into(),
                title: "Morning trek from Ranch to CEDAR".into(),
                description: "Visited both Capitan Bayong and the Dila Falls trail inside CEDAR Impalutao.".into(),
                travel_date: "2026-11-21".into(),
            },
        )
        .await
        .expect("owner update");
        assert_eq!(updated["destination_slug"], "cedar");
        assert_eq!(updated["is_owner"], true);

        let (public_tours, _) = public_catalog::browse("tours", None, None, None, None, 1)
            .await
            .unwrap();
        assert!(
            public_tours
                .iter()
                .all(|doc| doc.get_str("title").unwrap_or("") != "Morning trek from Ranch to CEDAR")
        );

        tourist_experiences::delete("tourist-a", &post_id)
            .await
            .expect("owner delete");
        assert!(
            tourist_experiences::get_for_tourist("tourist-a", &post_id)
                .await
                .unwrap()
                .is_none()
        );

        // 5. Guide Destination submissions + duplicate detection + pending isolation
        assert!(
            guide_destinations::submit(
                "guide-1",
                "Marco Guide",
                GuideDestinationDraft {
                    title: "Mt. Kulago".into(),
                    summary: Some("Peak near ranch.".into()),
                    description: "Duplicate peak submission that must be blocked by normalized matching.".into(),
                    location: "Brgy. Bontongon, Impasug-ong".into(),
                    category: "Mountain Trail".into(),
                    activities: Some("Hiking".into()),
                    accessibility: Some("Foot trail".into()),
                },
            )
            .await
            .is_err()
        );

        let sub = guide_destinations::submit(
            "guide-1",
            "Marco Guide",
            GuideDestinationDraft {
                title: "Tagolwanen Cultural Weaving Village".into(),
                summary: Some("Community weaving center in Impasug-ong.".into()),
                description: "Local Higaonon community weaving heritage visit coordinated with barangay elders.".into(),
                location: "Brgy. Guihean, Impasug-ong".into(),
                category: "Cultural Heritage".into(),
                activities: Some("Weaving demonstration, cultural storytelling".into()),
                accessibility: Some("Accessible by van or habal-habal from Sayre Highway".into()),
            },
        )
        .await
        .expect("guide destination submission");
        let sub_slug = sub["slug"].as_str().unwrap().to_owned();
        assert_eq!(sub["published"], false);

        assert!(
            public_catalog::detail("destinations", &sub_slug)
                .await
                .unwrap()
                .is_none()
        );
        assert!(guide_destinations::withdraw("guide-2", &sub_slug).await.is_err());

        guide_destinations::update_pending(
            "guide-1",
            &sub_slug,
            GuideDestinationDraft {
                title: "Tagolwanen Cultural Weaving Center".into(),
                summary: Some("Updated summary.".into()),
                description: "Updated community weaving visit details awaiting administrator verification.".into(),
                location: "Barangay Guihean, Impasug-ong".into(),
                category: "Cultural Heritage".into(),
                activities: Some("Weaving demonstration".into()),
                accessibility: Some("Paved barangay road".into()),
            },
        )
        .await
        .expect("update own pending destination");

        guide_destinations::withdraw("guide-1", &sub_slug)
            .await
            .expect("withdraw own pending destination");

        db.drop().await.unwrap();
    })
    .await;
}
