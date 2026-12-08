use laravel::testing::prelude::*;

#[laravel::test]
async fn auth_forms_reject_missing_security_tokens(app: Application) {
    app.post("/api/v1/auth/login")
        .json(json!({ "email": "visitor@example.com", "password": "AnyPassword1!" }))
        .await
        .assert_unprocessable();
    app.post("/api/v1/auth/register")
        .json(json!({ "name": "Visitor", "email": "visitor@example.com",
            "password": "StrongPassword1!", "password_confirmation": "StrongPassword1!" }))
        .await
        .assert_unprocessable();
}

#[laravel::test]
async fn guests_cannot_read_notifications(app: Application) {
    app.get("/api/v1/notifications")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
}
