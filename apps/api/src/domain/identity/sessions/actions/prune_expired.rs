use laravel::time::{Dates, Span};

use crate::domain::identity::sessions::PruneReport;
use crate::domain::identity::sessions::models::{AccessToken, Device, RefreshToken};

/// Deletes tokens that expired more than `retention` ago, then devices left with no refresh tokens
/// (signed out or expired) that haven't changed in that time.
///
/// Used refresh tokens are kept until they expire so that reuse can still be detected.
pub async fn prune_expired(retention: Span) -> laravel::Result<PruneReport> {
    let cutoff = laravel::now().minus(retention);

    let access_tokens = AccessToken::query()
        .filter(AccessToken::expires_at.lt(cutoff.clone()))
        .delete()
        .await?;

    let refresh_tokens = RefreshToken::query()
        .filter(RefreshToken::expires_at.lt(cutoff.clone()))
        .delete()
        .await?;

    let devices = Device::query()
        .doesnt_have(Device::refresh_tokens)
        .filter(Device::updated_at.lt(cutoff))
        .delete()
        .await?;

    Ok(PruneReport {
        access_tokens,
        refresh_tokens,
        devices,
    })
}
