use laravel::auth::EmailVerification;

use crate::domain::identity::User;

/// Marks the signed-in user's email as verified, using the signed link from their verification email.
///
/// An expired or altered link fails with a `403` (`InvalidSignature`); a link for another user or an
/// old address fails with a `403` (`InvalidVerificationLink`). Verifying twice succeeds both times.
pub async fn verify_email(verification: &EmailVerification<User>) -> laravel::Result<User> {
    verification.verify().await
}
