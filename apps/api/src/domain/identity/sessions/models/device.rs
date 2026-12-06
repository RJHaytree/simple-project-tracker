use laravel::auth::{Access, policy};
use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use super::{AccessToken, RefreshToken};
use crate::domain::identity::User;

/// A signed-in client, such as a phone or a CLI. Revoking it ends all of its tokens at once.
#[model]
pub struct Device {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub last_used_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub access_tokens: HasMany<AccessToken>,
    #[has_many]
    pub refresh_tokens: HasMany<RefreshToken>,
}

impl Device {
    pub fn is_revoked(&self) -> bool {
        self.revoked_at.is_some()
    }

    /// The user's devices that are still signed in (not revoked, with a usable refresh token), most recently used first.
    pub async fn signed_in_for(user: &User) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::user_id.eq(user.id))
            .filter(Self::revoked_at.is_null())
            .has_where(
                Self::refresh_tokens,
                RefreshToken::used_at.is_null() & RefreshToken::expires_at.gt(laravel::now()),
            )
            .latest(Self::last_used_at)
            .get()
            .await
    }

    /// The device that `access_token` was issued to.
    pub async fn for_access_token(access_token: &str) -> laravel::Result<Option<Self>> {
        let Some(token) = AccessToken::find_by_plain(access_token).await? else {
            return Ok(None);
        };

        Self::find(token.device_id).await
    }
}

pub struct DevicePolicy;

#[policy]
impl DevicePolicy {
    /// Users may only sign out their own devices. Other users' devices are reported as missing.
    pub fn revoke(user: &User, device: &Device) -> Access {
        if device.user_id == user.id && !device.is_revoked() {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
