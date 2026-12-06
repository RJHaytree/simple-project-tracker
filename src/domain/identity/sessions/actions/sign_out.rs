use super::revoke_device;
use crate::domain::identity::sessions::Device;

/// Signs out the device that `access_token` belongs to.
pub async fn sign_out(access_token: &str) -> laravel::Result<()> {
    if let Some(device) = Device::for_access_token(access_token).await? {
        revoke_device(device).await?;
    }

    Ok(())
}
