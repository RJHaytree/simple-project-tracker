use laravel::model::update;

use crate::domain::identity::{AccessToken, Device, User};

/// Resolves the user behind an unexpired access token on a device that is still signed in.
pub async fn authenticate_access_token(plain: &str) -> laravel::Result<Option<User>> {
    let Some(token) = AccessToken::find_by_plain(plain).await? else {
        return Ok(None);
    };

    if token.is_expired() {
        return Ok(None);
    }

    let Some(mut device) = Device::find(token.device_id).await? else {
        return Ok(None);
    };

    if device.is_revoked() {
        return Ok(None);
    }

    update!(device {
        last_used_at: laravel::now()
    })
    .await?;

    User::find(device.user_id).await
}
