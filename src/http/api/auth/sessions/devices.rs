use laravel::http::NoContent;
use laravel::prelude::*;

use super::resources::DeviceResource;
use crate::domain::identity::User;
use crate::domain::identity::sessions::{self, Device, DevicePolicy};

/// The signed-in user's devices, flagging the one making this request.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Json<Vec<DeviceResource>>> {
    let current = match request.bearer_token() {
        Some(access_token) => Device::for_access_token(access_token).await?,
        None => None,
    };
    let current_id = current.map(|device| device.id);

    let devices = Device::signed_in_for(&user)
        .await?
        .into_iter()
        .map(|device| DeviceResource::new(device, current_id))
        .collect();

    Ok(Json(devices))
}

/// Signs out one of the user's devices.
pub async fn destroy(user: Authenticated<User>, device: Device) -> laravel::Result<NoContent> {
    user.authorize(DevicePolicy::revoke, &device).await?;

    sessions::revoke_device(device).await?;

    Ok(NoContent)
}
