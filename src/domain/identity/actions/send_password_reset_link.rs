use laravel::auth::{Passwords, ResetPasswordEmail};
use laravel::mail;

use crate::domain::identity::{User, app_links};

/// Emails a reset link to the account with `email`, if there is one.
///
/// Sends nothing (and reports nothing) for unknown emails, so callers can't learn which accounts exist.
pub async fn send_password_reset_link(passwords: &Passwords<User>, email: &str) -> laravel::Result<()> {
    passwords
        .send_reset_link_with(email, async |user, token| {
            let url = app_links::password_reset(&token, email)?;

            mail::to(&user).queue(ResetPasswordEmail { url, token }).await
        })
        .await
}
