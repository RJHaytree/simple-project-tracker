use super::revoke_device;
use crate::domain::identity::User;
use crate::domain::identity::sessions::Device;

/// Signs `user` out of every device except `keep`, or out of all of them when `keep` is `None`.
pub async fn revoke_other_devices(user: &User, keep: Option<&Device>) -> laravel::Result<()> {
    let devices = Device::query()
        .filter(Device::user_id.eq(user.id))
        .filter(Device::revoked_at.is_null())
        .get()
        .await?;

    for device in devices {
        if keep.is_some_and(|kept| kept.id == device.id) {
            continue;
        }

        revoke_device(device).await?;
    }

    Ok(())
}
