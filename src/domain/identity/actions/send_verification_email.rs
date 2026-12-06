use laravel::auth::{MustVerifyEmail, VerificationEmail};
use laravel::mail;

use crate::domain::identity::{User, app_links};

/// Emails `user` a link to verify their address, unless it's already verified.
///
/// `signed_api_url` is the API's signed verification URL (the HTTP layer owns its routes, so it
/// signs the link); the email carries the matching app link instead.
pub async fn send_verification_email(user: &User, signed_api_url: &str) -> laravel::Result<()> {
    if user.has_verified_email() {
        return Ok(());
    }

    let url = app_links::email_verification(signed_api_url)?;

    mail::to(user).queue(VerificationEmail { url }).await
}
