use laravel::db;
use laravel::model::create;
use laravel::time::{Dates, Span};

use crate::config::auth::TokenLifetimes;
use crate::domain::identity::User;
use crate::domain::identity::sessions::TokenPair;
use crate::domain::identity::sessions::models::{AccessToken, Device, RefreshToken};
use crate::domain::identity::sessions::secret::Secret;

/// Signs `user` in on a new device and issues its first access/refresh pair.
pub async fn start(user: &User, device_name: &str) -> laravel::Result<TokenPair> {
    db::transaction(async |_| {
        let device = create!(Device {
            user_id: user.id,
            name: device_name,
            last_used_at: laravel::now(),
        })
        .await?;

        issue_pair(&device).await
    })
    .await
}

pub(super) async fn issue_pair(device: &Device) -> laravel::Result<TokenPair> {
    let lifetimes = laravel::config().section::<TokenLifetimes>().clone();
    let access = Secret::generate();
    let refresh = Secret::generate();

    create!(AccessToken {
        device_id: device.id,
        token: access.hash,
        expires_at: laravel::now().plus(Span::try_from(*lifetimes.access)?),
    })
    .await?;

    create!(RefreshToken {
        device_id: device.id,
        token: refresh.hash,
        expires_at: laravel::now().plus(Span::try_from(*lifetimes.refresh)?),
    })
    .await?;

    Ok(TokenPair {
        access_token: access.plain,
        access_token_expires_in_secs: lifetimes.access.as_secs(),
        refresh_token: refresh.plain,
        refresh_token_expires_in_secs: lifetimes.refresh.as_secs(),
    })
}
