use laravel::auth::{EmailVerification, MustVerifyEmail};
use laravel::prelude::*;
use laravel::url;
use sha1::{Digest, Sha1};

use crate::domain::identity::{User, verification};
use crate::http::api::auth::resources::MessageResource;

/// Sends a new verification email to the signed-in user.
pub async fn store(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<MessageResource>> {
    if user.has_verified_email() {
        return Ok(Json(MessageResource {
            message: "Your email is already verified.",
        }));
    }

    verification::send_email(&user, &signed_url(&user)?).await?;

    Ok(Json(MessageResource {
        message: "We've sent you a new verification link.",
    }))
}

/// Verifies the signed-in user's email. The app calls this with the path and query from the emailed link.
#[laravel::auth::page(verify_email)]
pub async fn verify(email_verification: EmailVerification<User>) -> laravel::Result<Json<MessageResource>> {
    verification::verify(&email_verification).await?;

    Ok(Json(MessageResource {
        message: "Your email is verified.",
    }))
}

/// A link to [`verify`] that works for 60 minutes, in the form the framework's `EmailVerification::verify`
/// checks: the user's ID and the SHA-1 hex of their email. Signed here rather than with
/// `EmailVerification::url` because that needs a signed-in user, and registration doesn't have one.
pub(in crate::http::api::auth) fn signed_url(user: &User) -> laravel::Result<String> {
    let email_hash = hex::encode(Sha1::digest(user.email.as_bytes()));

    url::temporary_signed_route(
        verify,
        60.minutes(),
        [("id", user.id.to_string()), ("hash", email_hash)],
    )
}
