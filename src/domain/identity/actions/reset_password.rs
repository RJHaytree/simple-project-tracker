use laravel::auth::Passwords;
use laravel::hash::Password;

use super::revoke_other_devices;
use crate::domain::identity::User;

/// Sets a new password using an emailed reset token, then signs the user out everywhere.
///
/// An invalid or expired token fails validation on `email`. Each token works once and expires after 60 minutes.
pub async fn reset_password(
    passwords: &Passwords<User>,
    email: &str,
    token: &str,
    password: &Password,
) -> laravel::Result<()> {
    let user = passwords.reset(email, token, password).await?;

    revoke_other_devices(&user, None).await
}
