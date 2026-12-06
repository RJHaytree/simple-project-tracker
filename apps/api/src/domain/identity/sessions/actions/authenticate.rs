use laravel::model::update;

use crate::domain::identity::User;
use crate::domain::identity::sessions::models::{AccessToken, Device};

/// Resolves the user behind an unexpired access token on a device that is still signed in.
pub async fn authenticate(access_token: &str) -> laravel::Result<Option<User>> {
    let Some(token) = AccessToken::find_by_plain(access_token).await? else {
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
