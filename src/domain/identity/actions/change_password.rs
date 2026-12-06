use laravel::hash::Password;
use laravel::model::update;

use super::revoke_other_devices;
use crate::domain::identity::{Device, User};

/// Sets a new password and signs the user out of every device except `current`, so anyone else
/// holding their tokens loses access while the device making the change stays signed in.
pub async fn change_password(mut user: User, password: &Password, current: Option<&Device>) -> laravel::Result<()> {
    update!(user { password: password }).await?;

    revoke_other_devices(&user, current).await
}
