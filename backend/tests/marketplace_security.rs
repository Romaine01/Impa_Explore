use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_manage_marketplace_content(app: Application) {
    app.get("/api/v1/admin/marketplace/destinations")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/v1/guide/profile")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/v1/admin/guide-profiles")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/v1/guide/itineraries")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/v1/guide/gallery")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn invalid_public_slugs_do_not_query_private_data(app: Application) {
    app.get("/api/v1/guides/INVALID%2Fslug")
        .header("Accept", "application/json")
        .await
        .assert_not_found();
}
