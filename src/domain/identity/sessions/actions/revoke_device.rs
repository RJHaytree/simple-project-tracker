use laravel::model::update;

use crate::domain::identity::sessions::models::{AccessToken, Device, RefreshToken};

/// Signs a device out: marks it revoked and deletes all of its tokens.
pub async fn revoke_device(mut device: Device) -> laravel::Result<()> {
    update!(device {
        revoked_at: laravel::now()
    })
    .await?;

    AccessToken::query()
        .filter(AccessToken::device_id.eq(device.id))
        .delete()
        .await?;

    RefreshToken::query()
        .filter(RefreshToken::device_id.eq(device.id))
        .delete()
        .await?;

    Ok(())
}
