use laravel::model::model;
use laravel::time::{Dates, Timestamp};

use crate::domain::identity::sessions::secret;

/// A short-lived bearer token for one device. Only its SHA-256 hash is stored.
#[model]
pub struct AccessToken {
    pub id: u64,
    pub device_id: u64,
    #[serde(skip)]
    pub token: String,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl AccessToken {
    pub async fn find_by_plain(plain: &str) -> laravel::Result<Option<Self>> {
        Self::first_where(Self::token.eq(secret::hash(plain))).await
    }

    pub fn is_expired(&self) -> bool {
        self.expires_at.is_past()
    }
}
