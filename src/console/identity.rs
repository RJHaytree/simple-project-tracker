use laravel::console::{Console, command};
use laravel::time::ToSpan;

use crate::domain::identity::sessions;

/// Delete expired API tokens and devices that are no longer signed in.
#[command("auth:prune-expired")]
async fn prune_expired(
    /// Keep expired tokens and signed-out devices for this many hours before deleting them.
    #[arg(long, default_value_t = 24)]
    hours: u32,
    console: &mut Console,
) -> laravel::Result<()> {
    let report = sessions::prune_expired(i64::from(hours).hours()).await?;

    console.success(format!(
        "Pruned {} access tokens, {} refresh tokens and {} devices.",
        report.access_tokens, report.refresh_tokens, report.devices
    ));

    Ok(())
}
