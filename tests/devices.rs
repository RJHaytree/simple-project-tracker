use app::domain::identity::User;
use app::domain::identity::sessions::{self, Device};
use laravel::testing::prelude::*;

async fn device_for(access_token: &str) -> laravel::Result<Device> {
    Ok(Device::for_access_token(access_token)
        .await?
        .expect("the access token belongs to a device"))
}

#[laravel::test]
async fn listing_devices_flags_the_current_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let phone = sessions::start(&user, "phone").await?;
    sessions::start(&user, "laptop").await?;

    app.get("/api/v1/auth/devices")
        .token(&phone.access_token)
        .await
        .assert_ok()
        .assert_json_count(2)
        .assert_json_fragment(json!({ "name": "phone", "is_current": true }))
        .assert_json_fragment(json!({ "name": "laptop", "is_current": false }));

    Ok(())
}

#[laravel::test]
async fn signed_out_devices_are_not_listed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let phone = sessions::start(&user, "phone").await?;
    let laptop = sessions::start(&user, "laptop").await?;

    sessions::sign_out(&laptop.access_token).await?;

    app.get("/api/v1/auth/devices")
        .token(&phone.access_token)
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json_missing(json!({ "name": "laptop" }));

    Ok(())
}

#[laravel::test]
async fn other_users_devices_are_not_listed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let phone = sessions::start(&user, "phone").await?;
    sessions::start(&stranger, "stranger-phone").await?;

    app.get("/api/v1/auth/devices")
        .token(&phone.access_token)
        .await
        .assert_json_count(1)
        .assert_json_missing(json!({ "name": "stranger-phone" }));

    Ok(())
}

#[laravel::test]
async fn a_user_can_sign_out_another_of_their_devices(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let phone = sessions::start(&user, "phone").await?;
    let laptop = sessions::start(&user, "laptop").await?;
    let laptop_device = device_for(&laptop.access_token).await?;

    app.delete(format!("/api/v1/auth/devices/{}", laptop_device.id))
        .token(&phone.access_token)
        .await
        .assert_no_content();

    app.get("/api/v1/auth/me")
        .token(&laptop.access_token)
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn signing_out_someone_elses_device_is_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let phone = sessions::start(&user, "phone").await?;
    let theirs = sessions::start(&stranger, "stranger-phone").await?;
    let their_device = device_for(&theirs.access_token).await?;

    app.delete(format!("/api/v1/auth/devices/{}", their_device.id))
        .token(&phone.access_token)
        .await
        .assert_not_found();

    app.get("/api/v1/auth/me").token(&theirs.access_token).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn devices_require_a_token(app: Application) {
    app.get("/api/v1/auth/devices").await.assert_unauthorized();
}
