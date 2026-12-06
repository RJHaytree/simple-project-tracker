use app::domain::identity::{User, sessions};
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

const NEW_PASSWORD: &str = "a-brand-new-password-456";

#[laravel::test]
async fn requesting_a_reset_link_emails_a_link_to_the_frontend(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory() { email: "taylor@example.com" }).await?;

    app.post("/api/v1/auth/forgot-password")
        .json(json!({ "email": "Taylor@Example.com" }))
        .await
        .assert_ok()
        .assert_json(json!({ "message": "If that email has an account, we've sent it a reset link." }));

    let emails = mail.queued::<ResetPasswordEmail>();
    assert_eq!(emails.len(), 1);

    let email = emails[0].mailable();
    let expected = format!(
        "http://localhost:3000/password-reset/{}?email=taylor%40example.com",
        email.token
    );
    assert_eq!(email.url, expected, "reset link for {}", user.email);

    Ok(())
}

#[laravel::test]
async fn requesting_a_reset_link_for_an_unknown_email_looks_the_same(app: Application) {
    let mail = mail::fake();

    app.post("/api/v1/auth/forgot-password")
        .json(json!({ "email": "nobody@example.com" }))
        .await
        .assert_ok()
        .assert_json(json!({ "message": "If that email has an account, we've sent it a reset link." }));

    assert!(mail.queued::<ResetPasswordEmail>().is_empty());
}

#[laravel::test]
async fn a_valid_reset_token_sets_the_new_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    create!(User::factory() { email: "taylor@example.com", password: "old-password" }).await?;

    app.post("/api/v1/auth/forgot-password")
        .json(json!({ "email": "taylor@example.com" }))
        .await
        .assert_ok();
    let token = mail.queued::<ResetPasswordEmail>()[0].mailable().token.clone();

    app.post("/api/v1/auth/reset-password")
        .json(json!({
            "token": token,
            "email": "taylor@example.com",
            "password": NEW_PASSWORD,
            "password_confirmation": NEW_PASSWORD,
        }))
        .await
        .assert_ok();

    app.post("/api/v1/auth/login")
        .json(json!({ "email": "taylor@example.com", "password": NEW_PASSWORD, "device_name": "phone" }))
        .await
        .assert_created();

    Ok(())
}

#[laravel::test]
async fn resetting_the_password_signs_out_every_device(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory() { email: "taylor@example.com" }).await?;
    let phone = sessions::start(&user, "phone").await?;

    app.post("/api/v1/auth/forgot-password")
        .json(json!({ "email": "taylor@example.com" }))
        .await
        .assert_ok();
    let token = mail.queued::<ResetPasswordEmail>()[0].mailable().token.clone();

    app.post("/api/v1/auth/reset-password")
        .json(json!({
            "token": token,
            "email": "taylor@example.com",
            "password": NEW_PASSWORD,
            "password_confirmation": NEW_PASSWORD,
        }))
        .await
        .assert_ok();

    app.get("/api/v1/auth/me")
        .token(&phone.access_token)
        .await
        .assert_unauthorized();

    app.post("/api/v1/auth/refresh")
        .json(json!({ "refresh_token": phone.refresh_token }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn an_invalid_reset_token_is_rejected(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "taylor@example.com" }).await?;

    app.post("/api/v1/auth/reset-password")
        .json(json!({
            "token": "not-a-real-token",
            "email": "taylor@example.com",
            "password": NEW_PASSWORD,
            "password_confirmation": NEW_PASSWORD,
        }))
        .await
        .assert_unprocessable()
        .assert_json(json!({ "errors": { "email": ["This password reset token is invalid."] } }));

    Ok(())
}

#[laravel::test]
async fn a_reset_token_only_works_once(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    create!(User::factory() { email: "taylor@example.com" }).await?;

    app.post("/api/v1/auth/forgot-password")
        .json(json!({ "email": "taylor@example.com" }))
        .await
        .assert_ok();
    let token = mail.queued::<ResetPasswordEmail>()[0].mailable().token.clone();
    let reset = json!({
        "token": token,
        "email": "taylor@example.com",
        "password": NEW_PASSWORD,
        "password_confirmation": NEW_PASSWORD,
    });

    app.post("/api/v1/auth/reset-password")
        .json(reset.clone())
        .await
        .assert_ok();

    app.post("/api/v1/auth/reset-password")
        .json(reset)
        .await
        .assert_unprocessable();

    Ok(())
}

#[laravel::test]
async fn changing_the_password_requires_the_current_one(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "old-password" }).await?;
    let phone = sessions::start(&user, "phone").await?;

    app.put("/api/v1/auth/password")
        .token(&phone.access_token)
        .json(json!({
            "current_password": "wrong-password",
            "password": NEW_PASSWORD,
            "password_confirmation": NEW_PASSWORD,
        }))
        .await
        .assert_unprocessable()
        .assert_json_path_where("errors.current_password", |errors: Vec<String>| !errors.is_empty());

    Ok(())
}

#[laravel::test]
async fn changing_the_password_sets_the_new_one(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "taylor@example.com", password: "old-password" }).await?;
    let phone = sessions::start(&user, "phone").await?;

    app.put("/api/v1/auth/password")
        .token(&phone.access_token)
        .json(json!({
            "current_password": "old-password",
            "password": NEW_PASSWORD,
            "password_confirmation": NEW_PASSWORD,
        }))
        .await
        .assert_no_content();

    app.post("/api/v1/auth/login")
        .json(json!({ "email": "taylor@example.com", "password": NEW_PASSWORD, "device_name": "laptop" }))
        .await
        .assert_created();

    Ok(())
}

#[laravel::test]
async fn changing_the_password_keeps_this_device_and_signs_out_the_others(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "old-password" }).await?;
    let phone = sessions::start(&user, "phone").await?;
    let laptop = sessions::start(&user, "laptop").await?;

    app.put("/api/v1/auth/password")
        .token(&phone.access_token)
        .json(json!({
            "current_password": "old-password",
            "password": NEW_PASSWORD,
            "password_confirmation": NEW_PASSWORD,
        }))
        .await
        .assert_no_content();

    app.get("/api/v1/auth/me").token(&phone.access_token).await.assert_ok();

    app.get("/api/v1/auth/me")
        .token(&laptop.access_token)
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn changing_the_password_requires_a_token(app: Application) {
    app.put("/api/v1/auth/password")
        .json(json!({
            "current_password": "old-password",
            "password": NEW_PASSWORD,
            "password_confirmation": NEW_PASSWORD,
        }))
        .await
        .assert_unauthorized();
}
