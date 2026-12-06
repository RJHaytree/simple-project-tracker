use app::domain::identity::{User, sessions};
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

const FRONTEND: &str = "http://localhost:3000";

/// The app opens `{FRONTEND_URL}/verify-email/…` and calls the API at `/api/v1/auth/verify-email/…` with the same path and query.
fn api_path_from(app_link: &str) -> String {
    let path = app_link
        .strip_prefix(FRONTEND)
        .expect("verification links open the frontend");

    format!("/api/v1/auth{path}")
}

#[laravel::test]
async fn registering_emails_a_verification_link_into_the_app(app: Application) {
    let mail = mail::fake();

    app.post("/api/v1/auth/register")
        .json(json!({
            "name": "Taylor",
            "email": "taylor@example.com",
            "password": "secret-password-123",
            "password_confirmation": "secret-password-123",
            "device_name": "phone",
        }))
        .await
        .assert_created()
        .assert_json(json!({ "user": { "email_verified_at": null } }));

    let emails = mail.queued::<VerificationEmail>();
    assert_eq!(emails.len(), 1);

    let url = &emails[0].mailable().url;
    assert!(url.starts_with(&format!("{FRONTEND}/verify-email/")), "{url}");
    assert!(url.contains("signature="), "{url}");
}

#[laravel::test]
async fn the_link_from_registration_verifies_the_email(app: Application) {
    let mail = mail::fake();

    let registered = app
        .post("/api/v1/auth/register")
        .json(json!({
            "name": "Taylor",
            "email": "taylor@example.com",
            "password": "secret-password-123",
            "password_confirmation": "secret-password-123",
            "device_name": "phone",
        }))
        .await
        .json();
    let access_token = registered["access_token"].as_str().unwrap_or_default();
    let path = api_path_from(&mail.queued::<VerificationEmail>()[0].mailable().url);

    app.get(path).token(access_token).await.assert_ok();
}

#[laravel::test]
async fn opening_the_link_verifies_the_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;
    let phone = sessions::start(&user, "phone").await?;

    app.post("/api/v1/auth/email/verification-notification")
        .token(&phone.access_token)
        .await
        .assert_ok();
    let link = mail.queued::<VerificationEmail>()[0].mailable().url.clone();

    app.get(api_path_from(&link))
        .token(&phone.access_token)
        .await
        .assert_ok()
        .assert_json(json!({ "message": "Your email is verified." }));

    app.get("/api/v1/auth/me")
        .token(&phone.access_token)
        .await
        .assert_json_path_where("email_verified_at", |verified_at: Option<String>| verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn opening_the_link_twice_still_succeeds(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;
    let phone = sessions::start(&user, "phone").await?;

    app.post("/api/v1/auth/email/verification-notification")
        .token(&phone.access_token)
        .await
        .assert_ok();
    let path = api_path_from(&mail.queued::<VerificationEmail>()[0].mailable().url);

    app.get(&path).token(&phone.access_token).await.assert_ok();

    app.get(&path).token(&phone.access_token).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_verified_user_is_not_sent_another_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let phone = sessions::start(&user, "phone").await?;

    app.post("/api/v1/auth/email/verification-notification")
        .token(&phone.access_token)
        .await
        .assert_ok()
        .assert_json(json!({ "message": "Your email is already verified." }));

    assert!(mail.queued::<VerificationEmail>().is_empty());

    Ok(())
}

#[laravel::test]
async fn a_tampered_link_is_rejected(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;
    let phone = sessions::start(&user, "phone").await?;

    app.post("/api/v1/auth/email/verification-notification")
        .token(&phone.access_token)
        .await
        .assert_ok();
    let path = api_path_from(&mail.queued::<VerificationEmail>()[0].mailable().url);
    let tampered = path.replace("signature=", "signature=0");

    app.get(tampered).token(&phone.access_token).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn an_expired_link_is_rejected(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;
    let phone = sessions::start(&user, "phone").await?;

    app.post("/api/v1/auth/email/verification-notification")
        .token(&phone.access_token)
        .await
        .assert_ok();
    let path = api_path_from(&mail.queued::<VerificationEmail>()[0].mailable().url);

    app.travel(61.minutes());
    let refreshed = sessions::refresh(&phone.refresh_token).await?;

    app.get(path).token(&refreshed.access_token).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn another_users_link_is_rejected(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let owner = User::factory().unverified().create().await?;
    let stranger = User::factory().unverified().create().await?;
    let owner_phone = sessions::start(&owner, "phone").await?;
    let stranger_phone = sessions::start(&stranger, "phone").await?;

    app.post("/api/v1/auth/email/verification-notification")
        .token(&owner_phone.access_token)
        .await
        .assert_ok();
    let path = api_path_from(&mail.queued::<VerificationEmail>()[0].mailable().url);

    app.get(path)
        .token(&stranger_phone.access_token)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn verifying_requires_a_token(app: Application) {
    app.get("/api/v1/auth/verify-email/1/abc").await.assert_unauthorized();
}
