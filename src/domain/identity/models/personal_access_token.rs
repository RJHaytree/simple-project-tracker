use laravel::model::model;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

/// A named API token belonging to a user. Only a SHA-256 hash of the token is stored.
#[model]
pub struct PersonalAccessToken {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    #[serde(skip)]
    pub token: String,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl PersonalAccessToken {
    pub async fn find_by_plain(plain: &str) -> laravel::Result<Option<Self>> {
        Self::first_where(Self::token.eq(hash_token(plain))).await
    }
}

pub fn hash_token(plain: &str) -> String {
    hex::encode(Sha256::digest(plain))
}
