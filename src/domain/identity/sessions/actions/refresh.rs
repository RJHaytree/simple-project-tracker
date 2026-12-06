use laravel::db;
use laravel::model::update;

use super::revoke_device;
use super::start::issue_pair;
use crate::domain::identity::sessions::models::{AccessToken, Device, RefreshToken};
use crate::domain::identity::sessions::{InvalidRefreshToken, TokenPair};

/// Exchanges a refresh token for a new pair, retiring the old refresh token and the device's access tokens.
///
/// A refresh token can only be used once. Presenting a used one means it was copied, so the
/// whole device is signed out (refresh token reuse detection).
pub async fn refresh(refresh_token: &str) -> laravel::Result<TokenPair> {
    let Some(refresh) = RefreshToken::find_by_plain(refresh_token).await? else {
        return Err(InvalidRefreshToken.into());
    };

    let Some(device) = Device::find(refresh.device_id).await? else {
        return Err(InvalidRefreshToken.into());
    };

    if device.is_revoked() || refresh.is_expired() {
        return Err(InvalidRefreshToken.into());
    }

    let rotated = db::transaction(async |_| {
        let claimed = update!(RefreshToken::query()
            .filter(RefreshToken::id.eq(refresh.id))
            .filter(RefreshToken::used_at.is_null())
        {
            used_at: laravel::now(),
        })
        .await?;

        if claimed == 0 {
            return Ok(None);
        }

        AccessToken::query()
            .filter(AccessToken::device_id.eq(device.id))
            .delete()
            .await?;

        Ok(Some(issue_pair(&device).await?))
    })
    .await?;

    let Some(pair) = rotated else {
        revoke_device(device).await?;
        return Err(InvalidRefreshToken.into());
    };

    Ok(pair)
}
