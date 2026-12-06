use laravel::auth::{Passwords, ResetPasswordEmail};
use laravel::mail;
use url::Url;

use crate::config::frontend::Frontend;
use crate::domain::identity::User;

/// Emails a reset link to the account with `email`, if there is one.
///
/// Sends nothing (and reports nothing) for unknown emails, so callers can't learn which accounts
/// exist. The link opens `{FRONTEND_URL}/password-reset/{token}?email=…`, where the app collects
/// the new password and calls the reset endpoint.
pub async fn send_password_reset_link(passwords: &Passwords<User>, email: &str) -> laravel::Result<()> {
    passwords
        .send_reset_link_with(email, async |user, token| {
            let url = reset_url(&token, email)?;

            mail::to(&user).queue(ResetPasswordEmail { url, token }).await
        })
        .await
}

fn reset_url(token: &str, email: &str) -> laravel::Result<String> {
    let frontend = laravel::config().section::<Frontend>().clone();
    let mut url = Url::parse(&frontend.url)?;

    url.path_segments_mut()
        .map_err(|()| laravel::Error::msg("FRONTEND_URL must be an http(s) URL"))?
        .pop_if_empty()
        .extend(["password-reset", token]);
    url.query_pairs_mut().append_pair("email", email);

    Ok(url.into())
}
