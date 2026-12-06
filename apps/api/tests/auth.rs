use app::domain::identity::{User, sessions};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn registering_creates_the_user_and_returns_a_token_pair(app: Application) {
    app.post("/api/v1/auth/register")
        .json(json!({
            "name": "Taylor",
            "email": "Taylor@Example.com",
            "password": "secret-password-123",
            "password_confirmation": "secret-password-123",
            "device_name": "phone",
        }))
        .await
        .assert_created()
        .assert_json(json!({
            "user": { "name": "Taylor", "email": "taylor@example.com" },
            "token_type": "Bearer",
            "expires_in": 900,
            "refresh_token_expires_in": 2_592_000,
        }))
        .assert_json_path_where("access_token", |token: String| token.len() == 40)
        .assert_json_path_where("refresh_token", |token: String| token.len() == 40)
        .assert_json_missing_path("user.password");

    app.assert_database_has("devices", json!({ "name": "phone" })).await;
}

#[laravel::test]
async fn registering_with_a_taken_email_is_rejected(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "taylor@example.com" }).await?;

    app.post("/api/v1/auth/register")
        .json(json!({
            "name": "Taylor",
            "email": "taylor@example.com",
            "password": "secret-password-123",
            "password_confirmation": "secret-password-123",
            "device_name": "phone",
        }))
        .await
        .assert_unprocessable();

    Ok(())
}

#[laravel::test]
async fn logging_in_with_valid_credentials_returns_a_token_pair(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "taylor@example.com", password: "password" }).await?;

    app.post("/api/v1/auth/login")
        .json(json!({ "email": "taylor@example.com", "password": "password", "device_name": "phone" }))
        .await
        .assert_created()
        .assert_json(json!({ "token_type": "Bearer" }))
        .assert_json_path_where("access_token", |token: String| token.len() == 40)
        .assert_json_path_where("refresh_token", |token: String| token.len() == 40);

    Ok(())
}

#[laravel::test]
async fn logging_in_with_a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "taylor@example.com", password: "password" }).await?;

    app.post("/api/v1/auth/login")
        .json(json!({ "email": "taylor@example.com", "password": "wrong", "device_name": "phone" }))
        .await
        .assert_unprocessable();

    app.assert_database_empty("devices").await;

    Ok(())
}

#[laravel::test]
async fn logging_in_is_throttled_after_five_failed_attempts(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "taylor@example.com", password: "password" }).await?;
    let wrong = json!({ "email": "taylor@example.com", "password": "wrong", "device_name": "phone" });

    for _ in 0..5 {
        app.post("/api/v1/auth/login")
            .json(wrong.clone())
            .await
            .assert_unprocessable();
    }

    app.post("/api/v1/auth/login")
        .json(wrong)
        .await
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn the_current_user_requires_a_token(app: Application) {
    app.get("/api/v1/auth/me").await.assert_unauthorized();
}

#[laravel::test]
async fn an_unknown_access_token_is_unauthorized(app: Application) {
    app.get("/api/v1/auth/me")
        .token("not-a-real-token")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn a_valid_access_token_returns_the_current_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let pair = sessions::start(&user, "phone").await?;

    app.get("/api/v1/auth/me")
        .token(&pair.access_token)
        .await
        .assert_ok()
        .assert_json(json!({ "id": user.id, "email": user.email }))
        .assert_json_missing_path("password");

    Ok(())
}

#[laravel::test]
async fn an_expired_access_token_is_unauthorized(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let pair = sessions::start(&user, "phone").await?;

    app.travel(16.minutes());

    app.get("/api/v1/auth/me")
        .token(&pair.access_token)
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn refreshing_returns_a_new_token_pair(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let pair = sessions::start(&user, "phone").await?;

    let response = app
        .post("/api/v1/auth/refresh")
        .json(json!({ "refresh_token": pair.refresh_token }))
        .await;

    response
        .assert_ok()
        .assert_json(json!({ "token_type": "Bearer", "expires_in": 900 }));

    let body = response.json();
    assert_ne!(body["access_token"], json!(pair.access_token));
    assert_ne!(body["refresh_token"], json!(pair.refresh_token));

    Ok(())
}

#[laravel::test]
async fn refreshing_works_after_the_access_token_has_expired(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let pair = sessions::start(&user, "phone").await?;

    app.travel(1.hour());

    app.post("/api/v1/auth/refresh")
        .json(json!({ "refresh_token": pair.refresh_token }))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn refreshing_retires_the_previous_access_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let pair = sessions::start(&user, "phone").await?;

    let rotated = app
        .post("/api/v1/auth/refresh")
        .json(json!({ "refresh_token": pair.refresh_token }))
        .await
        .json();

    app.get("/api/v1/auth/me")
        .token(&pair.access_token)
        .await
        .assert_unauthorized();

    let new_access_token = rotated["access_token"].as_str().unwrap_or_default();
    app.get("/api/v1/auth/me").token(new_access_token).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn reusing_a_refresh_token_signs_the_device_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let pair = sessions::start(&user, "phone").await?;

    let rotated = app
        .post("/api/v1/auth/refresh")
        .json(json!({ "refresh_token": pair.refresh_token }))
        .await
        .json();

    app.post("/api/v1/auth/refresh")
        .json(json!({ "refresh_token": pair.refresh_token }))
        .await
        .assert_unauthorized();

    let new_access_token = rotated["access_token"].as_str().unwrap_or_default();
    app.get("/api/v1/auth/me")
        .token(new_access_token)
        .await
        .assert_unauthorized();

    let new_refresh_token = rotated["refresh_token"].as_str().unwrap_or_default();
    app.post("/api/v1/auth/refresh")
        .json(json!({ "refresh_token": new_refresh_token }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn an_expired_refresh_token_is_unauthorized(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let pair = sessions::start(&user, "phone").await?;

    app.travel(31.days());

    app.post("/api/v1/auth/refresh")
        .json(json!({ "refresh_token": pair.refresh_token }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn an_unknown_refresh_token_is_unauthorized(app: Application) {
    app.post("/api/v1/auth/refresh")
        .json(json!({ "refresh_token": "not-a-real-token" }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn signing_out_ends_both_tokens_for_that_device(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let pair = sessions::start(&user, "phone").await?;

    app.post("/api/v1/auth/logout")
        .token(&pair.access_token)
        .await
        .assert_no_content();

    app.get("/api/v1/auth/me")
        .token(&pair.access_token)
        .await
        .assert_unauthorized();

    app.post("/api/v1/auth/refresh")
        .json(json!({ "refresh_token": pair.refresh_token }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn signing_out_one_device_leaves_other_devices_signed_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let phone = sessions::start(&user, "phone").await?;
    let laptop = sessions::start(&user, "laptop").await?;

    app.post("/api/v1/auth/logout")
        .token(&phone.access_token)
        .await
        .assert_no_content();

    app.get("/api/v1/auth/me").token(&laptop.access_token).await.assert_ok();

    Ok(())
}
