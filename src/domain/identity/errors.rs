/// The refresh token is unknown, expired, already used, or belongs to a signed-out device.
/// The client must sign in again. Mapped to `401` in `src/app.rs`.
#[derive(Debug, thiserror::Error)]
#[error("The refresh token is invalid or has expired.")]
pub struct InvalidRefreshToken;
