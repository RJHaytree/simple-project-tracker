use laravel::model::model;
use laravel::time::{Dates, Timestamp};

use crate::domain::identity::sessions::secret;

/// A single-use token that exchanges for a new access/refresh pair. Kept after use so reuse can be detected.
#[model]
pub struct RefreshToken {
    pub id: u64,
    pub device_id: u64,
    #[serde(skip)]
    pub token: String,
    pub expires_at: Timestamp,
    pub used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl RefreshToken {
    pub async fn find_by_plain(plain: &str) -> laravel::Result<Option<Self>> {
        Self::first_where(Self::token.eq(secret::hash(plain))).await
    }

    pub fn is_expired(&self) -> bool {
        self.expires_at.is_past()
    }
}
