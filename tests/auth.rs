use app::domain::identity::{User, actions};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn registering_creates_the_user_and_returns_a_token(app: Application) {
    app.post("/api/register")
        .json(json!({
            "name": "Taylor",
            "email": "Taylor@Example.com",
            "password": "secret-password-123",
            "password_confirmation": "secret-password-123",
            "device_name": "cli",
        }))
        .await
        .assert_created()
        .assert_json(json!({ "user": { "name": "Taylor", "email": "taylor@example.com" } }))
        .assert_json_path_where("token", |token: String| token.len() == 40)
        .assert_json_missing_path("user.password");

    app.assert_database_count("personal_access_tokens", 1).await;
}

#[laravel::test]
async fn registering_with_a_taken_email_is_rejected(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "taylor@example.com" }).await?;

    app.post("/api/register")
        .json(json!({
            "name": "Taylor",
            "email": "taylor@example.com",
            "password": "secret-password-123",
            "password_confirmation": "secret-password-123",
            "device_name": "cli",
        }))
        .await
        .assert_unprocessable();

    Ok(())
}

#[laravel::test]
async fn logging_in_with_valid_credentials_returns_a_token(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "taylor@example.com", password: "password" }).await?;

    app.post("/api/tokens")
        .json(json!({ "email": "taylor@example.com", "password": "password", "device_name": "cli" }))
        .await
        .assert_created()
        .assert_json_path_where("token", |token: String| token.len() == 40);

    Ok(())
}

#[laravel::test]
async fn logging_in_with_a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "taylor@example.com", password: "password" }).await?;

    app.post("/api/tokens")
        .json(json!({ "email": "taylor@example.com", "password": "wrong", "device_name": "cli" }))
        .await
        .assert_unprocessable();

    app.assert_database_empty("personal_access_tokens").await;

    Ok(())
}

#[laravel::test]
async fn logging_in_is_throttled_after_five_failed_attempts(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "taylor@example.com", password: "password" }).await?;
    let wrong = json!({ "email": "taylor@example.com", "password": "wrong", "device_name": "cli" });

    for _ in 0..5 {
        app.post("/api/tokens").json(wrong.clone()).await.assert_unprocessable();
    }

    app.post("/api/tokens").json(wrong).await.assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn the_current_user_requires_a_token(app: Application) {
    app.get("/api/user").await.assert_unauthorized();
}

#[laravel::test]
async fn an_unknown_token_is_unauthorized(app: Application) {
    app.get("/api/user")
        .token("not-a-real-token")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn a_valid_token_returns_the_current_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = actions::issue_token(&user, "cli").await?;

    app.get("/api/user")
        .token(&token)
        .await
        .assert_ok()
        .assert_json(json!({ "id": user.id, "email": user.email }))
        .assert_json_missing_path("password");

    Ok(())
}

#[laravel::test]
async fn revoking_the_current_token_stops_it_working(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = actions::issue_token(&user, "cli").await?;

    app.delete("/api/tokens/current")
        .token(&token)
        .await
        .assert_no_content();

    app.get("/api/user").token(&token).await.assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn revoking_one_token_leaves_the_users_other_tokens_working(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let phone = actions::issue_token(&user, "phone").await?;
    let laptop = actions::issue_token(&user, "laptop").await?;

    app.delete("/api/tokens/current")
        .token(&phone)
        .await
        .assert_no_content();

    app.get("/api/user").token(&laptop).await.assert_ok();

    Ok(())
}
