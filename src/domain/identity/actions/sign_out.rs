use super::revoke_device;
use crate::domain::identity::{AccessToken, Device};

/// Signs out the device that `access_token` belongs to.
pub async fn sign_out(access_token: &str) -> laravel::Result<()> {
    let Some(token) = AccessToken::find_by_plain(access_token).await? else {
        return Ok(());
    };

    if let Some(device) = Device::find(token.device_id).await? {
        revoke_device(device).await?;
    }

    Ok(())
}
